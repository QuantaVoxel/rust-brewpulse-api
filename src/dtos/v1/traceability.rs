use rust_decimal::Decimal;
use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};

use crate::dtos::v1::formulation::beer_styles::BeerStyleResponse;
use crate::dtos::v1::formulation::yeast_generations::YeastGenerationResponse;
use crate::dtos::v1::formulation::yeast_strains::YeastStrainResponse;
use crate::dtos::v1::inventory::ingredients::IngredientResponse;
use crate::dtos::v1::inventory::inventory_lots::InventoryLotResponse;
use crate::dtos::v1::inventory::suppliers::SupplierResponse;
use crate::dtos::v1::packaging::packaged_inventory::PackagedInventoryResponse;
use crate::dtos::v1::packaging::packaging_runs::PackagingRunResponse;
use crate::dtos::v1::packaging::packaging_types::PackagingTypeResponse;
use crate::dtos::v1::production::batches::BatchResponse;
use crate::dtos::v1::production::brewhouse_logs::BrewhouseLogResponse;
use crate::dtos::v1::production::bright_tank_logs::BrightTankLogResponse;
use crate::dtos::v1::production::dry_hopping_logs::DryHoppingLogResponse;
use crate::dtos::v1::production::fermentation_logs::FermentationLogResponse;
use crate::dtos::v1::production::waste_logs::WasteLogResponse;
use crate::dtos::v1::quality::lab_tests::LabTestResponse;
use crate::dtos::v1::quality::sensory_panels::SensoryPanelResponse;
use crate::dtos::v1::quality::sensory_results::SensoryResultResponse;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TraceRecipeIngredientItem {
    pub recipe_ingredient_id: i32,
    pub ingredient_id: i32,
    pub name: String,
    pub unit_of_measure: String,
    pub amount: Decimal,
    pub addition_time_minutes: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TraceRecipeDetail {
    pub id: i32,
    pub style_id: i32,
    pub name: String,
    pub target_og: Decimal,
    pub target_fg: Decimal,
    pub target_abv: Decimal,
    pub target_ibu: i32,
    pub style: BeerStyleResponse,
    pub ingredients: Vec<TraceRecipeIngredientItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TraceYeastDetail {
    pub generation: YeastGenerationResponse,
    pub strain: YeastStrainResponse,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TraceDryHoppingAddition {
    pub dry_hopping_log: DryHoppingLogResponse,
    pub inventory_lot: InventoryLotResponse,
    pub ingredient: IngredientResponse,
    pub supplier: SupplierResponse,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TraceSensoryPanel {
    pub panel: SensoryPanelResponse,
    pub results: Vec<SensoryResultResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TracePackagingRun {
    pub packaging_run: PackagingRunResponse,
    pub packaging_type: PackagingTypeResponse,
    pub packaged_inventories: Vec<PackagedInventoryResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchTraceResponse {
    pub batch: BatchResponse,
    pub recipe: TraceRecipeDetail,
    pub yeast: TraceYeastDetail,
    pub brewhouse_logs: Vec<BrewhouseLogResponse>,
    pub fermentation_logs: Vec<FermentationLogResponse>,
    pub dry_hopping_additions: Vec<TraceDryHoppingAddition>,
    pub bright_tank_logs: Vec<BrightTankLogResponse>,
    pub waste_logs: Vec<WasteLogResponse>,
    pub lab_tests: Vec<LabTestResponse>,
    pub sensory_panels: Vec<TraceSensoryPanel>,
    pub packaging_runs: Vec<TracePackagingRun>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PackagedInventoryTraceResponse {
    pub packaged_inventory: PackagedInventoryResponse,
    pub packaging_run: PackagingRunResponse,
    pub packaging_type: PackagingTypeResponse,
    pub batch_trace: BatchTraceResponse,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchAuditTargets {
    pub recipe_name: String,
    pub target_og: Decimal,
    pub target_fg: Decimal,
    pub target_abv: Decimal,
    pub target_ibu: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchAuditActuals {
    pub avg_mash_temperature: Option<Decimal>,
    pub avg_mash_ph: Option<Decimal>,
    pub avg_pre_boil_gravity: Option<Decimal>,
    pub initial_fermentation_gravity: Option<Decimal>,
    pub final_fermentation_gravity: Option<Decimal>,
    pub min_fermentation_temperature: Option<Decimal>,
    pub max_fermentation_temperature: Option<Decimal>,
    pub latest_fermentation_ph: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchAuditQaSummary {
    pub total_lab_tests: usize,
    pub passed_lab_tests: usize,
    pub failed_lab_tests: usize,
    pub sensory_panel_count: usize,
    pub avg_sensory_rating: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchAuditWasteSummary {
    pub total_waste_events: usize,
    pub total_volume_lost_gallons: Decimal,
    pub loss_percentage: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchAuditResponse {
    pub batch: BatchResponse,
    pub targets: BatchAuditTargets,
    pub actuals: BatchAuditActuals,
    pub qa_summary: BatchAuditQaSummary,
    pub waste_summary: BatchAuditWasteSummary,
}
