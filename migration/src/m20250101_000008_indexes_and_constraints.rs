use sea_orm_migration::prelude::*;

use crate::m20250101_000002_operations_and_assets::{
    Departments, Employees, Equipment, MaintenanceLogs,
};
use crate::m20250101_000003_inventory_and_suppliers::{Ingredients, InventoryLots};
use crate::m20250101_000004_recipes_and_yeast::{
    RecipeIngredients, Recipes, YeastGenerations,
};
use crate::m20250101_000005_production_and_cellar::{
    Batches, BrewhouseLogs, BrightTankLogs, DryHoppingLogs, FermentationLogs, WasteLogs,
};
use crate::m20250101_000006_quality_and_sensory::{
    LabTests, SensoryPanels, SensoryResults,
};
use crate::m20250101_000007_packaging_sales_shipments::{
    PackagedInventory, PackagingRuns, SalesOrderItems, SalesOrders, Shipments,
};

#[derive(DeriveMigrationName)]
pub struct Migration;

const CHECK_CONSTRAINTS: &[(&str, &str, &str)] = &[
    // 002: operations & assets
    ("equipment", "chk_equipment_capacity_positive", "capacity_gallons > 0"),
    ("maintenance_logs", "chk_maintenance_logs_cost_non_negative", "cost >= 0"),
    // 003: inventory & suppliers
    ("inventory_lots", "chk_inventory_lots_qty_positive", "quantity_received > 0"),
    ("inventory_lots", "chk_inventory_lots_dates", "expiration_date >= received_date"),
    // 004: recipes & yeast
    ("recipes", "chk_recipes_target_og_positive", "target_og > 0"),
    ("recipes", "chk_recipes_target_fg_positive", "target_fg > 0"),
    ("recipes", "chk_recipes_target_abv_non_negative", "target_abv >= 0"),
    ("recipes", "chk_recipes_target_ibu_non_negative", "target_ibu >= 0"),
    ("recipe_ingredients", "chk_recipe_ingredients_amount_positive", "amount > 0"),
    ("recipe_ingredients", "chk_recipe_ingredients_addition_time_non_negative", "addition_time_minutes >= 0"),
    ("yeast_strains", "chk_yeast_strains_attenuation_range", "attenuation_rate >= 0 AND attenuation_rate <= 100"),
    ("yeast_generations", "chk_yeast_generations_number_non_negative", "generation_number >= 0"),
    // 005: production & cellar
    ("batches", "chk_batches_volume_positive", "volume_gallons > 0"),
    ("brewhouse_logs", "chk_brewhouse_logs_mash_ph_range", "mash_ph >= 0 AND mash_ph <= 14"),
    ("brewhouse_logs", "chk_brewhouse_logs_boil_time_non_negative", "boil_time_minutes >= 0"),
    ("brewhouse_logs", "chk_brewhouse_logs_pre_boil_gravity_positive", "pre_boil_gravity > 0"),
    ("fermentation_logs", "chk_fermentation_logs_gravity_positive", "gravity > 0"),
    ("fermentation_logs", "chk_fermentation_logs_ph_range", "ph >= 0 AND ph <= 14"),
    ("dry_hopping_logs", "chk_dry_hopping_logs_amount_positive", "amount > 0"),
    ("bright_tank_logs", "chk_bright_tank_logs_carbonation_non_negative", "carbonation_vol >= 0"),
    ("waste_logs", "chk_waste_logs_volume_positive", "volume_lost_gallons > 0"),
    // 006: quality & sensory
    ("quality_parameters", "chk_quality_parameters_bounds", "max_acceptable >= min_acceptable"),
    ("sensory_panels", "chk_sensory_panels_rating_range", "overall_rating >= 0 AND overall_rating <= 99.9"),
    ("sensory_results", "chk_sensory_results_score_range", "score >= 0 AND score <= 100"),
    ("sensory_results", "chk_sensory_results_aroma_score_range", "aroma_score >= 0 AND aroma_score <= 100"),
    ("sensory_results", "chk_sensory_results_flavor_score_range", "flavor_score >= 0 AND flavor_score <= 100"),
    ("sensory_results", "chk_sensory_results_appearance_score_range", "appearance_score >= 0 AND appearance_score <= 100"),
    // 007: packaging, sales & shipments
    ("packaging_types", "chk_packaging_types_volume_positive", "volume_ounces > 0"),
    ("packaging_runs", "chk_packaging_runs_quantity_positive", "quantity_packaged > 0"),
    ("packaged_inventory", "chk_packaged_inventory_quantity_non_negative", "quantity_available >= 0"),
    ("sales_orders", "chk_sales_orders_total_non_negative", "total_amount >= 0"),
    ("sales_order_items", "chk_sales_order_items_qty_positive", "quantity_ordered > 0"),
    ("sales_order_items", "chk_sales_order_items_price_non_negative", "unit_price >= 0"),
];

async fn create_fk_index<T, C>(
    manager: &SchemaManager<'_>,
    name: &str,
    table: T,
    col: C,
) -> Result<(), DbErr>
where
    T: Iden + 'static,
    C: IntoIndexColumn,
{
    manager
        .create_index(
            Index::create()
                .if_not_exists()
                .name(name)
                .table(table)
                .col(col)
                .to_owned(),
        )
        .await
}

async fn drop_fk_index<T>(
    manager: &SchemaManager<'_>,
    name: &str,
    table: T,
) -> Result<(), DbErr>
where
    T: Iden + 'static,
{
    manager
        .drop_index(Index::drop().if_exists().name(name).table(table).to_owned())
        .await
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // B-tree indexes on all 37 foreign key columns
        create_fk_index(manager, "idx_departments_brewery_id", Departments::Table, Departments::BreweryId).await?;
        create_fk_index(manager, "idx_employees_department_id", Employees::Table, Employees::DepartmentId).await?;
        create_fk_index(manager, "idx_equipment_brewery_id", Equipment::Table, Equipment::BreweryId).await?;
        create_fk_index(manager, "idx_equipment_type_id", Equipment::Table, Equipment::TypeId).await?;
        create_fk_index(manager, "idx_maintenance_logs_equipment_id", MaintenanceLogs::Table, MaintenanceLogs::EquipmentId).await?;
        create_fk_index(manager, "idx_maintenance_logs_employee_id", MaintenanceLogs::Table, MaintenanceLogs::EmployeeId).await?;

        create_fk_index(manager, "idx_ingredients_category_id", Ingredients::Table, Ingredients::CategoryId).await?;
        create_fk_index(manager, "idx_inventory_lots_ingredient_id", InventoryLots::Table, InventoryLots::IngredientId).await?;
        create_fk_index(manager, "idx_inventory_lots_supplier_id", InventoryLots::Table, InventoryLots::SupplierId).await?;

        create_fk_index(manager, "idx_recipes_style_id", Recipes::Table, Recipes::StyleId).await?;
        create_fk_index(manager, "idx_recipe_ingredients_recipe_id", RecipeIngredients::Table, RecipeIngredients::RecipeId).await?;
        create_fk_index(manager, "idx_recipe_ingredients_ingredient_id", RecipeIngredients::Table, RecipeIngredients::IngredientId).await?;
        create_fk_index(manager, "idx_yeast_generations_yeast_strain_id", YeastGenerations::Table, YeastGenerations::YeastStrainId).await?;

        create_fk_index(manager, "idx_batches_recipe_id", Batches::Table, Batches::RecipeId).await?;
        create_fk_index(manager, "idx_batches_yeast_generation_id", Batches::Table, Batches::YeastGenerationId).await?;
        create_fk_index(manager, "idx_brewhouse_logs_batch_id", BrewhouseLogs::Table, BrewhouseLogs::BatchId).await?;
        create_fk_index(manager, "idx_fermentation_logs_batch_id", FermentationLogs::Table, FermentationLogs::BatchId).await?;
        create_fk_index(manager, "idx_fermentation_logs_vessel_id", FermentationLogs::Table, FermentationLogs::VesselId).await?;
        create_fk_index(manager, "idx_dry_hopping_logs_batch_id", DryHoppingLogs::Table, DryHoppingLogs::BatchId).await?;
        create_fk_index(manager, "idx_dry_hopping_logs_lot_id", DryHoppingLogs::Table, DryHoppingLogs::LotId).await?;
        create_fk_index(manager, "idx_bright_tank_logs_batch_id", BrightTankLogs::Table, BrightTankLogs::BatchId).await?;
        create_fk_index(manager, "idx_bright_tank_logs_vessel_id", BrightTankLogs::Table, BrightTankLogs::VesselId).await?;
        create_fk_index(manager, "idx_waste_logs_batch_id", WasteLogs::Table, WasteLogs::BatchId).await?;
        create_fk_index(manager, "idx_waste_logs_employee_id", WasteLogs::Table, WasteLogs::EmployeeId).await?;

        create_fk_index(manager, "idx_lab_tests_batch_id", LabTests::Table, LabTests::BatchId).await?;
        create_fk_index(manager, "idx_lab_tests_parameter_id", LabTests::Table, LabTests::ParameterId).await?;
        create_fk_index(manager, "idx_lab_tests_tester_id", LabTests::Table, LabTests::TesterId).await?;
        create_fk_index(manager, "idx_sensory_panels_batch_id", SensoryPanels::Table, SensoryPanels::BatchId).await?;
        create_fk_index(manager, "idx_sensory_results_panel_id", SensoryResults::Table, SensoryResults::PanelId).await?;
        create_fk_index(manager, "idx_sensory_results_employee_id", SensoryResults::Table, SensoryResults::EmployeeId).await?;

        create_fk_index(manager, "idx_packaging_runs_batch_id", PackagingRuns::Table, PackagingRuns::BatchId).await?;
        create_fk_index(manager, "idx_packaging_runs_packaging_type_id", PackagingRuns::Table, PackagingRuns::PackagingTypeId).await?;
        create_fk_index(manager, "idx_packaged_inventory_packaging_run_id", PackagedInventory::Table, PackagedInventory::PackagingRunId).await?;
        create_fk_index(manager, "idx_sales_orders_customer_id", SalesOrders::Table, SalesOrders::CustomerId).await?;
        create_fk_index(manager, "idx_sales_order_items_order_id", SalesOrderItems::Table, SalesOrderItems::OrderId).await?;
        create_fk_index(manager, "idx_sales_order_items_packaged_inventory_id", SalesOrderItems::Table, SalesOrderItems::PackagedInventoryId).await?;
        create_fk_index(manager, "idx_shipments_order_id", Shipments::Table, Shipments::OrderId).await?;

        // PostgreSQL CHECK constraints
        let conn = manager.get_connection();
        for &(table, name, expr) in CHECK_CONSTRAINTS {
            let sql = format!("ALTER TABLE \"{table}\" ADD CONSTRAINT \"{name}\" CHECK ({expr})");
            conn.execute_unprepared(&sql).await?;
        }

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let conn = manager.get_connection();
        for &(table, name, _) in CHECK_CONSTRAINTS.iter().rev() {
            let sql = format!("ALTER TABLE \"{table}\" DROP CONSTRAINT IF EXISTS \"{name}\"");
            conn.execute_unprepared(&sql).await?;
        }

        drop_fk_index(manager, "idx_shipments_order_id", Shipments::Table).await?;
        drop_fk_index(manager, "idx_sales_order_items_packaged_inventory_id", SalesOrderItems::Table).await?;
        drop_fk_index(manager, "idx_sales_order_items_order_id", SalesOrderItems::Table).await?;
        drop_fk_index(manager, "idx_sales_orders_customer_id", SalesOrders::Table).await?;
        drop_fk_index(manager, "idx_packaged_inventory_packaging_run_id", PackagedInventory::Table).await?;
        drop_fk_index(manager, "idx_packaging_runs_packaging_type_id", PackagingRuns::Table).await?;
        drop_fk_index(manager, "idx_packaging_runs_batch_id", PackagingRuns::Table).await?;

        drop_fk_index(manager, "idx_sensory_results_employee_id", SensoryResults::Table).await?;
        drop_fk_index(manager, "idx_sensory_results_panel_id", SensoryResults::Table).await?;
        drop_fk_index(manager, "idx_sensory_panels_batch_id", SensoryPanels::Table).await?;
        drop_fk_index(manager, "idx_lab_tests_tester_id", LabTests::Table).await?;
        drop_fk_index(manager, "idx_lab_tests_parameter_id", LabTests::Table).await?;
        drop_fk_index(manager, "idx_lab_tests_batch_id", LabTests::Table).await?;

        drop_fk_index(manager, "idx_waste_logs_employee_id", WasteLogs::Table).await?;
        drop_fk_index(manager, "idx_waste_logs_batch_id", WasteLogs::Table).await?;
        drop_fk_index(manager, "idx_bright_tank_logs_vessel_id", BrightTankLogs::Table).await?;
        drop_fk_index(manager, "idx_bright_tank_logs_batch_id", BrightTankLogs::Table).await?;
        drop_fk_index(manager, "idx_dry_hopping_logs_lot_id", DryHoppingLogs::Table).await?;
        drop_fk_index(manager, "idx_dry_hopping_logs_batch_id", DryHoppingLogs::Table).await?;
        drop_fk_index(manager, "idx_fermentation_logs_vessel_id", FermentationLogs::Table).await?;
        drop_fk_index(manager, "idx_fermentation_logs_batch_id", FermentationLogs::Table).await?;
        drop_fk_index(manager, "idx_brewhouse_logs_batch_id", BrewhouseLogs::Table).await?;
        drop_fk_index(manager, "idx_batches_yeast_generation_id", Batches::Table).await?;
        drop_fk_index(manager, "idx_batches_recipe_id", Batches::Table).await?;

        drop_fk_index(manager, "idx_yeast_generations_yeast_strain_id", YeastGenerations::Table).await?;
        drop_fk_index(manager, "idx_recipe_ingredients_ingredient_id", RecipeIngredients::Table).await?;
        drop_fk_index(manager, "idx_recipe_ingredients_recipe_id", RecipeIngredients::Table).await?;
        drop_fk_index(manager, "idx_recipes_style_id", Recipes::Table).await?;

        drop_fk_index(manager, "idx_inventory_lots_supplier_id", InventoryLots::Table).await?;
        drop_fk_index(manager, "idx_inventory_lots_ingredient_id", InventoryLots::Table).await?;
        drop_fk_index(manager, "idx_ingredients_category_id", Ingredients::Table).await?;

        drop_fk_index(manager, "idx_maintenance_logs_employee_id", MaintenanceLogs::Table).await?;
        drop_fk_index(manager, "idx_maintenance_logs_equipment_id", MaintenanceLogs::Table).await?;
        drop_fk_index(manager, "idx_equipment_type_id", Equipment::Table).await?;
        drop_fk_index(manager, "idx_equipment_brewery_id", Equipment::Table).await?;
        drop_fk_index(manager, "idx_employees_department_id", Employees::Table).await?;
        drop_fk_index(manager, "idx_departments_brewery_id", Departments::Table).await
    }
}
