use std::collections::{BTreeSet, HashMap};

use rust_decimal::Decimal;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};

use crate::dtos::v1::packaging::packaged_inventory::PackagedInventoryResponse;
use crate::dtos::v1::quality::sensory_results::SensoryResultResponse;
use crate::dtos::v1::traceability::{
    BatchAuditActuals, BatchAuditQaSummary, BatchAuditResponse, BatchAuditTargets,
    BatchAuditWasteSummary, BatchTraceResponse, PackagedInventoryTraceResponse,
    TraceDryHoppingAddition, TracePackagingRun, TraceRecipeDetail, TraceRecipeIngredientItem,
    TraceSensoryPanel, TraceYeastDetail,
};
use crate::entities::{
    batches, brewhouse_logs, bright_tank_logs, dry_hopping_logs, fermentation_logs, ingredients,
    inventory_lots, lab_tests, packaged_inventory, packaging_runs, packaging_types,
    prelude::{
        Batches, BeerStyles, BrewhouseLogs, BrightTankLogs, DryHoppingLogs, FermentationLogs,
        Ingredients, InventoryLots, LabTests, PackagedInventory, PackagingRuns, PackagingTypes,
        RecipeIngredients, Recipes, SensoryPanels, SensoryResults, Suppliers, WasteLogs,
        YeastGenerations, YeastStrains,
    },
    recipe_ingredients, recipes, sensory_panels, sensory_results, suppliers, waste_logs,
};
use crate::services::common::find_or_404;
use crate::{db, AppError, AppResult};

fn average_decimals(values: &[Decimal], dp: u32) -> Option<Decimal> {
    if values.is_empty() {
        return None;
    }
    let sum: Decimal = values.iter().copied().sum();
    let count = Decimal::from(i64::try_from(values.len()).unwrap_or(i64::MAX));
    Some((sum / count).round_dp(dp))
}

/// Pure aggregation helper for `GET /api/v1/batches/{id}/audit`.
pub fn build_batch_audit(
    batch: batches::Model,
    recipe: recipes::Model,
    brewhouse: Vec<brewhouse_logs::Model>,
    fermentation: Vec<fermentation_logs::Model>,
    labs: Vec<lab_tests::Model>,
    panels: Vec<sensory_panels::Model>,
    waste: Vec<waste_logs::Model>,
) -> BatchAuditResponse {
    let mash_temps: Vec<Decimal> = brewhouse.iter().map(|l| l.mash_temperature).collect();
    let mash_phs: Vec<Decimal> = brewhouse.iter().map(|l| l.mash_ph).collect();
    let pre_boil_gravities: Vec<Decimal> = brewhouse.iter().map(|l| l.pre_boil_gravity).collect();

    let initial_fermentation_gravity = fermentation.first().map(|l| l.gravity);
    let final_fermentation_gravity = fermentation.last().map(|l| l.gravity);
    let min_fermentation_temperature = fermentation.iter().map(|l| l.temperature).min();
    let max_fermentation_temperature = fermentation.iter().map(|l| l.temperature).max();
    let latest_fermentation_ph = fermentation.last().map(|l| l.ph);

    let total_lab_tests = labs.len();
    let passed_lab_tests = labs.iter().filter(|l| l.passed).count();
    let failed_lab_tests = total_lab_tests - passed_lab_tests;

    let sensory_panel_count = panels.len();
    let panel_ratings: Vec<Decimal> = panels.iter().map(|p| p.overall_rating).collect();
    let avg_sensory_rating = average_decimals(&panel_ratings, 1);

    let total_waste_events = waste.len();
    let total_volume_lost_gallons: Decimal = waste
        .iter()
        .map(|w| w.volume_lost_gallons)
        .sum::<Decimal>()
        .round_dp(2);
    let loss_percentage = if batch.volume_gallons > Decimal::ZERO {
        ((total_volume_lost_gallons / batch.volume_gallons) * Decimal::ONE_HUNDRED).round_dp(2)
    } else {
        Decimal::ZERO
    };

    BatchAuditResponse {
        batch: batch.into(),
        targets: BatchAuditTargets {
            recipe_name: recipe.name,
            target_og: recipe.target_og,
            target_fg: recipe.target_fg,
            target_abv: recipe.target_abv,
            target_ibu: recipe.target_ibu,
        },
        actuals: BatchAuditActuals {
            avg_mash_temperature: average_decimals(&mash_temps, 2),
            avg_mash_ph: average_decimals(&mash_phs, 2),
            avg_pre_boil_gravity: average_decimals(&pre_boil_gravities, 3),
            initial_fermentation_gravity,
            final_fermentation_gravity,
            min_fermentation_temperature,
            max_fermentation_temperature,
            latest_fermentation_ph,
        },
        qa_summary: BatchAuditQaSummary {
            total_lab_tests,
            passed_lab_tests,
            failed_lab_tests,
            sensory_panel_count,
            avg_sensory_rating,
        },
        waste_summary: BatchAuditWasteSummary {
            total_waste_events,
            total_volume_lost_gallons,
            loss_percentage,
        },
    }
}

pub async fn get_batch_trace(batch_id: i32) -> AppResult<BatchTraceResponse> {
    let conn = db::pool();
    let batch = find_or_404::<Batches>(batch_id, "Batch", conn).await?;

    let recipe = find_or_404::<Recipes>(batch.recipe_id, "Recipe", conn).await?;
    let style = find_or_404::<BeerStyles>(recipe.style_id, "BeerStyle", conn).await?;

    let recipe_ing_rows = RecipeIngredients::find()
        .filter(recipe_ingredients::Column::RecipeId.eq(recipe.id))
        .order_by_asc(recipe_ingredients::Column::Id)
        .all(conn)
        .await?;

    let recipe_ing_ids: Vec<i32> = recipe_ing_rows
        .iter()
        .map(|ri| ri.ingredient_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let recipe_ingredients_map: HashMap<i32, ingredients::Model> = if recipe_ing_ids.is_empty() {
        HashMap::new()
    } else {
        Ingredients::find()
            .filter(ingredients::Column::Id.is_in(recipe_ing_ids))
            .all(conn)
            .await?
            .into_iter()
            .map(|m| (m.id, m))
            .collect()
    };

    let mut trace_ingredients = Vec::with_capacity(recipe_ing_rows.len());
    for ri in recipe_ing_rows {
        let ing = recipe_ingredients_map.get(&ri.ingredient_id).ok_or_else(|| {
            AppError::not_found(format!("Ingredient {} not found", ri.ingredient_id))
        })?;
        trace_ingredients.push(TraceRecipeIngredientItem {
            recipe_ingredient_id: ri.id,
            ingredient_id: ri.ingredient_id,
            name: ing.name.clone(),
            unit_of_measure: ing.unit_of_measure.clone(),
            amount: ri.amount,
            addition_time_minutes: ri.addition_time_minutes,
        });
    }

    let yeast_gen =
        find_or_404::<YeastGenerations>(batch.yeast_generation_id, "YeastGeneration", conn).await?;
    let yeast_strain =
        find_or_404::<YeastStrains>(yeast_gen.yeast_strain_id, "YeastStrain", conn).await?;

    let brewhouse_rows = BrewhouseLogs::find()
        .filter(brewhouse_logs::Column::BatchId.eq(batch_id))
        .order_by_asc(brewhouse_logs::Column::Id)
        .all(conn)
        .await?;
    let fermentation_rows = FermentationLogs::find()
        .filter(fermentation_logs::Column::BatchId.eq(batch_id))
        .order_by_asc(fermentation_logs::Column::LogDate)
        .order_by_asc(fermentation_logs::Column::Id)
        .all(conn)
        .await?;
    let bright_tank_rows = BrightTankLogs::find()
        .filter(bright_tank_logs::Column::BatchId.eq(batch_id))
        .order_by_asc(bright_tank_logs::Column::Id)
        .all(conn)
        .await?;
    let waste_rows = WasteLogs::find()
        .filter(waste_logs::Column::BatchId.eq(batch_id))
        .order_by_asc(waste_logs::Column::Id)
        .all(conn)
        .await?;
    let lab_rows = LabTests::find()
        .filter(lab_tests::Column::BatchId.eq(batch_id))
        .order_by_asc(lab_tests::Column::Id)
        .all(conn)
        .await?;

    let dry_hop_rows = DryHoppingLogs::find()
        .filter(dry_hopping_logs::Column::BatchId.eq(batch_id))
        .order_by_asc(dry_hopping_logs::Column::Id)
        .all(conn)
        .await?;

    let lot_ids: Vec<i32> = dry_hop_rows
        .iter()
        .map(|d| d.lot_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let lots_map: HashMap<i32, inventory_lots::Model> = if lot_ids.is_empty() {
        HashMap::new()
    } else {
        InventoryLots::find()
            .filter(inventory_lots::Column::Id.is_in(lot_ids))
            .all(conn)
            .await?
            .into_iter()
            .map(|m| (m.id, m))
            .collect()
    };

    let hop_ing_ids: Vec<i32> = lots_map
        .values()
        .map(|l| l.ingredient_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let hop_ings_map: HashMap<i32, ingredients::Model> = if hop_ing_ids.is_empty() {
        HashMap::new()
    } else {
        Ingredients::find()
            .filter(ingredients::Column::Id.is_in(hop_ing_ids))
            .all(conn)
            .await?
            .into_iter()
            .map(|m| (m.id, m))
            .collect()
    };

    let sup_ids: Vec<i32> = lots_map
        .values()
        .map(|l| l.supplier_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let suppliers_map: HashMap<i32, suppliers::Model> = if sup_ids.is_empty() {
        HashMap::new()
    } else {
        Suppliers::find()
            .filter(suppliers::Column::Id.is_in(sup_ids))
            .all(conn)
            .await?
            .into_iter()
            .map(|m| (m.id, m))
            .collect()
    };

    let mut dry_hopping_additions = Vec::with_capacity(dry_hop_rows.len());
    for dh in dry_hop_rows {
        let lot = lots_map
            .get(&dh.lot_id)
            .cloned()
            .ok_or_else(|| AppError::not_found(format!("InventoryLot {} not found", dh.lot_id)))?;
        let ing = hop_ings_map.get(&lot.ingredient_id).cloned().ok_or_else(|| {
            AppError::not_found(format!("Ingredient {} not found", lot.ingredient_id))
        })?;
        let sup = suppliers_map.get(&lot.supplier_id).cloned().ok_or_else(|| {
            AppError::not_found(format!("Supplier {} not found", lot.supplier_id))
        })?;
        dry_hopping_additions.push(TraceDryHoppingAddition {
            dry_hopping_log: dh.into(),
            inventory_lot: lot.into(),
            ingredient: ing.into(),
            supplier: sup.into(),
        });
    }

    let panel_rows = SensoryPanels::find()
        .filter(sensory_panels::Column::BatchId.eq(batch_id))
        .order_by_asc(sensory_panels::Column::Id)
        .all(conn)
        .await?;
    let panel_ids: Vec<i32> = panel_rows.iter().map(|p| p.id).collect();
    let mut results_by_panel: HashMap<i32, Vec<SensoryResultResponse>> = HashMap::new();
    if !panel_ids.is_empty() {
        for r in SensoryResults::find()
            .filter(sensory_results::Column::PanelId.is_in(panel_ids))
            .order_by_asc(sensory_results::Column::Id)
            .all(conn)
            .await?
        {
            results_by_panel
                .entry(r.panel_id)
                .or_default()
                .push(r.into());
        }
    }
    let trace_panels: Vec<TraceSensoryPanel> = panel_rows
        .into_iter()
        .map(|p| {
            let pid = p.id;
            TraceSensoryPanel {
                panel: p.into(),
                results: results_by_panel.remove(&pid).unwrap_or_default(),
            }
        })
        .collect();

    let run_rows = PackagingRuns::find()
        .filter(packaging_runs::Column::BatchId.eq(batch_id))
        .order_by_asc(packaging_runs::Column::Id)
        .all(conn)
        .await?;
    let run_ids: Vec<i32> = run_rows.iter().map(|r| r.id).collect();
    let pkg_type_ids: Vec<i32> = run_rows
        .iter()
        .map(|r| r.packaging_type_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    let pkg_types_map: HashMap<i32, packaging_types::Model> = if pkg_type_ids.is_empty() {
        HashMap::new()
    } else {
        PackagingTypes::find()
            .filter(packaging_types::Column::Id.is_in(pkg_type_ids))
            .all(conn)
            .await?
            .into_iter()
            .map(|m| (m.id, m))
            .collect()
    };

    let mut inv_by_run: HashMap<i32, Vec<PackagedInventoryResponse>> = HashMap::new();
    if !run_ids.is_empty() {
        for inv in PackagedInventory::find()
            .filter(packaged_inventory::Column::PackagingRunId.is_in(run_ids))
            .order_by_asc(packaged_inventory::Column::Id)
            .all(conn)
            .await?
        {
            inv_by_run
                .entry(inv.packaging_run_id)
                .or_default()
                .push(inv.into());
        }
    }

    let mut trace_runs = Vec::with_capacity(run_rows.len());
    for run in run_rows {
        let pt = pkg_types_map
            .get(&run.packaging_type_id)
            .cloned()
            .ok_or_else(|| {
                AppError::not_found(format!("PackagingType {} not found", run.packaging_type_id))
            })?;
        let rid = run.id;
        trace_runs.push(TracePackagingRun {
            packaging_run: run.into(),
            packaging_type: pt.into(),
            packaged_inventories: inv_by_run.remove(&rid).unwrap_or_default(),
        });
    }

    Ok(BatchTraceResponse {
        batch: batch.into(),
        recipe: TraceRecipeDetail {
            id: recipe.id,
            style_id: recipe.style_id,
            name: recipe.name,
            target_og: recipe.target_og,
            target_fg: recipe.target_fg,
            target_abv: recipe.target_abv,
            target_ibu: recipe.target_ibu,
            style: style.into(),
            ingredients: trace_ingredients,
        },
        yeast: TraceYeastDetail {
            generation: yeast_gen.into(),
            strain: yeast_strain.into(),
        },
        brewhouse_logs: brewhouse_rows.into_iter().map(Into::into).collect(),
        fermentation_logs: fermentation_rows.into_iter().map(Into::into).collect(),
        dry_hopping_additions,
        bright_tank_logs: bright_tank_rows.into_iter().map(Into::into).collect(),
        waste_logs: waste_rows.into_iter().map(Into::into).collect(),
        lab_tests: lab_rows.into_iter().map(Into::into).collect(),
        sensory_panels: trace_panels,
        packaging_runs: trace_runs,
    })
}

pub async fn get_packaged_inventory_trace(
    packaged_inventory_id: i32,
) -> AppResult<PackagedInventoryTraceResponse> {
    let conn = db::pool();
    let inv =
        find_or_404::<PackagedInventory>(packaged_inventory_id, "PackagedInventory", conn).await?;
    let run = find_or_404::<PackagingRuns>(inv.packaging_run_id, "PackagingRun", conn).await?;
    let pkg_type =
        find_or_404::<PackagingTypes>(run.packaging_type_id, "PackagingType", conn).await?;
    let batch_trace = get_batch_trace(run.batch_id).await?;

    Ok(PackagedInventoryTraceResponse {
        packaged_inventory: inv.into(),
        packaging_run: run.into(),
        packaging_type: pkg_type.into(),
        batch_trace,
    })
}

pub async fn get_batch_audit(batch_id: i32) -> AppResult<BatchAuditResponse> {
    let conn = db::pool();
    let batch = find_or_404::<Batches>(batch_id, "Batch", conn).await?;
    let recipe = find_or_404::<Recipes>(batch.recipe_id, "Recipe", conn).await?;

    let brewhouse = BrewhouseLogs::find()
        .filter(brewhouse_logs::Column::BatchId.eq(batch_id))
        .order_by_asc(brewhouse_logs::Column::Id)
        .all(conn)
        .await?;
    let fermentation = FermentationLogs::find()
        .filter(fermentation_logs::Column::BatchId.eq(batch_id))
        .order_by_asc(fermentation_logs::Column::LogDate)
        .order_by_asc(fermentation_logs::Column::Id)
        .all(conn)
        .await?;
    let labs = LabTests::find()
        .filter(lab_tests::Column::BatchId.eq(batch_id))
        .all(conn)
        .await?;
    let panels = SensoryPanels::find()
        .filter(sensory_panels::Column::BatchId.eq(batch_id))
        .all(conn)
        .await?;
    let waste = WasteLogs::find()
        .filter(waste_logs::Column::BatchId.eq(batch_id))
        .all(conn)
        .await?;

    Ok(build_batch_audit(
        batch,
        recipe,
        brewhouse,
        fermentation,
        labs,
        panels,
        waste,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, NaiveDateTime};
    use std::str::FromStr;

    #[test]
    fn test_build_batch_audit_empty_and_populated() {
        let d = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
        let dt1 = NaiveDateTime::parse_from_str("2026-11-02 08:00:00", "%Y-%m-%d %H:%M:%S").unwrap();
        let dt2 = NaiveDateTime::parse_from_str("2026-11-10 08:00:00", "%Y-%m-%d %H:%M:%S").unwrap();

        let batch = batches::Model {
            id: 1,
            recipe_id: 2,
            yeast_generation_id: 3,
            brew_date: d,
            volume_gallons: Decimal::from_str("310.00").unwrap(),
        };
        let recipe = recipes::Model {
            id: 2,
            style_id: 1,
            name: "West Coast IPA".into(),
            target_og: Decimal::from_str("1.065").unwrap(),
            target_fg: Decimal::from_str("1.012").unwrap(),
            target_abv: Decimal::from_str("6.95").unwrap(),
            target_ibu: 65,
        };

        // Empty logs case
        let empty_audit = build_batch_audit(
            batch.clone(),
            recipe.clone(),
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        );
        assert!(empty_audit.actuals.avg_mash_temperature.is_none());
        assert!(empty_audit.actuals.initial_fermentation_gravity.is_none());
        assert!(empty_audit.qa_summary.avg_sensory_rating.is_none());
        assert_eq!(empty_audit.waste_summary.total_volume_lost_gallons, Decimal::ZERO);
        assert_eq!(empty_audit.waste_summary.loss_percentage, Decimal::ZERO);

        // Populated logs case
        let brewhouse = vec![brewhouse_logs::Model {
            id: 1,
            batch_id: 1,
            mash_temperature: Decimal::from_str("152.00").unwrap(),
            mash_ph: Decimal::from_str("5.35").unwrap(),
            boil_time_minutes: 60,
            pre_boil_gravity: Decimal::from_str("1.054").unwrap(),
        }];
        let fermentation = vec![
            fermentation_logs::Model {
                id: 1,
                batch_id: 1,
                vessel_id: 4,
                log_date: dt1,
                temperature: Decimal::from_str("20.20").unwrap(),
                gravity: Decimal::from_str("1.064").unwrap(),
                ph: Decimal::from_str("5.10").unwrap(),
            },
            fermentation_logs::Model {
                id: 2,
                batch_id: 1,
                vessel_id: 4,
                log_date: dt2,
                temperature: Decimal::from_str("18.80").unwrap(),
                gravity: Decimal::from_str("1.012").unwrap(),
                ph: Decimal::from_str("4.35").unwrap(),
            },
        ];
        let labs = vec![
            lab_tests::Model {
                id: 1,
                batch_id: 1,
                parameter_id: 1,
                tester_id: 1,
                test_date: dt2,
                measured_value: Decimal::from_str("4.3500").unwrap(),
                passed: true,
            },
            lab_tests::Model {
                id: 2,
                batch_id: 1,
                parameter_id: 2,
                tester_id: 1,
                test_date: dt2,
                measured_value: Decimal::from_str("0.1500").unwrap(),
                passed: false,
            },
        ];
        let panels = vec![sensory_panels::Model {
            id: 1,
            batch_id: 1,
            panel_date: d,
            overall_rating: Decimal::from_str("8.5").unwrap(),
        }];
        let waste = vec![waste_logs::Model {
            id: 1,
            batch_id: 1,
            employee_id: 1,
            waste_date: d,
            volume_lost_gallons: Decimal::from_str("12.50").unwrap(),
            reason: "Trub loss".into(),
        }];

        let audit = build_batch_audit(batch, recipe, brewhouse, fermentation, labs, panels, waste);
        assert_eq!(
            audit.actuals.initial_fermentation_gravity,
            Some(Decimal::from_str("1.064").unwrap())
        );
        assert_eq!(
            audit.actuals.final_fermentation_gravity,
            Some(Decimal::from_str("1.012").unwrap())
        );
        assert_eq!(
            audit.actuals.min_fermentation_temperature,
            Some(Decimal::from_str("18.80").unwrap())
        );
        assert_eq!(
            audit.actuals.max_fermentation_temperature,
            Some(Decimal::from_str("20.20").unwrap())
        );
        assert_eq!(
            audit.actuals.latest_fermentation_ph,
            Some(Decimal::from_str("4.35").unwrap())
        );
        assert_eq!(audit.qa_summary.total_lab_tests, 2);
        assert_eq!(audit.qa_summary.passed_lab_tests, 1);
        assert_eq!(audit.qa_summary.failed_lab_tests, 1);
        assert_eq!(
            audit.qa_summary.avg_sensory_rating,
            Some(Decimal::from_str("8.5").unwrap())
        );
        assert_eq!(
            audit.waste_summary.loss_percentage,
            Decimal::from_str("4.03").unwrap()
        );
    }
}
