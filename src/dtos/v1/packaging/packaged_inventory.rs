use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::packaged_inventory;
use crate::utils::validate_non_blank;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PackagedInventoryResponse {
    pub id: i32,
    pub packaging_run_id: i32,
    pub warehouse_location: String,
    pub quantity_available: i32,
}

impl From<packaged_inventory::Model> for PackagedInventoryResponse {
    fn from(m: packaged_inventory::Model) -> Self {
        Self {
            id: m.id,
            packaging_run_id: m.packaging_run_id,
            warehouse_location: m.warehouse_location,
            quantity_available: m.quantity_available,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct PackagedInventoryFilterQuery {
    pub packaging_run_id: Option<i32>,
    pub warehouse_location: Option<String>,
    pub in_stock: Option<bool>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreatePackagedInventoryRequest {
    #[validate(range(min = 1, message = "packaging_run_id must be positive"))]
    pub packaging_run_id: i32,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "warehouse_location must be between 1 and 100 characters"
        ),
        custom(
            function = "validate_non_blank",
            message = "warehouse_location cannot be blank"
        )
    )]
    pub warehouse_location: String,
    #[validate(range(min = 0, message = "quantity_available must be non-negative"))]
    pub quantity_available: i32,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdatePackagedInventoryRequest {
    #[validate(range(min = 1, message = "packaging_run_id must be positive"))]
    pub packaging_run_id: Option<i32>,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "warehouse_location must be between 1 and 100 characters"
        ),
        custom(
            function = "validate_non_blank",
            message = "warehouse_location cannot be blank"
        )
    )]
    pub warehouse_location: Option<String>,
    #[validate(range(min = 0, message = "quantity_available must be non-negative"))]
    pub quantity_available: Option<i32>,
}
