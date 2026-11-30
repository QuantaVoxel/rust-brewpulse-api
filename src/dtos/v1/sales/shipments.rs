use chrono::NaiveDate;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::shipments;
use crate::utils::validate_non_blank;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ShipmentResponse {
    pub id: i32,
    pub order_id: i32,
    pub ship_date: NaiveDate,
    pub tracking_number: String,
    pub carrier: String,
}

impl From<shipments::Model> for ShipmentResponse {
    fn from(m: shipments::Model) -> Self {
        Self {
            id: m.id,
            order_id: m.order_id,
            ship_date: m.ship_date,
            tracking_number: m.tracking_number,
            carrier: m.carrier,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct ShipmentFilterQuery {
    pub order_id: Option<i32>,
    pub carrier: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateShipmentRequest {
    #[validate(range(min = 1, message = "order_id must be positive"))]
    pub order_id: i32,
    pub ship_date: NaiveDate,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "tracking_number must be between 1 and 100 characters"
        ),
        custom(
            function = "validate_non_blank",
            message = "tracking_number cannot be blank"
        )
    )]
    pub tracking_number: String,
    #[validate(
        length(min = 1, max = 100, message = "carrier must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "carrier cannot be blank")
    )]
    pub carrier: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateShipmentRequest {
    #[validate(range(min = 1, message = "order_id must be positive"))]
    pub order_id: Option<i32>,
    pub ship_date: Option<NaiveDate>,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "tracking_number must be between 1 and 100 characters"
        ),
        custom(
            function = "validate_non_blank",
            message = "tracking_number cannot be blank"
        )
    )]
    pub tracking_number: Option<String>,
    #[validate(
        length(min = 1, max = 100, message = "carrier must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "carrier cannot be blank")
    )]
    pub carrier: Option<String>,
}
