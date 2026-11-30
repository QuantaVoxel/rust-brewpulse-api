use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};

use crate::entities::{
    batches, bright_tank_logs, dry_hopping_logs, fermentation_logs, waste_logs,
};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchResponse {
    pub id: i32,
    pub recipe_id: i32,
    pub yeast_generation_id: i32,
    pub brew_date: NaiveDate,
    pub volume_gallons: Decimal,
}

impl From<batches::Model> for BatchResponse {
    fn from(m: batches::Model) -> Self {
        Self {
            id: m.id,
            recipe_id: m.recipe_id,
            yeast_generation_id: m.yeast_generation_id,
            brew_date: m.brew_date,
            volume_gallons: m.volume_gallons,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FermentationLogResponse {
    pub id: i32,
    pub batch_id: i32,
    pub vessel_id: i32,
    pub log_date: NaiveDateTime,
    pub temperature: Decimal,
    pub gravity: Decimal,
    pub ph: Decimal,
}

impl From<fermentation_logs::Model> for FermentationLogResponse {
    fn from(m: fermentation_logs::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            vessel_id: m.vessel_id,
            log_date: m.log_date,
            temperature: m.temperature,
            gravity: m.gravity,
            ph: m.ph,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BrightTankLogResponse {
    pub id: i32,
    pub batch_id: i32,
    pub vessel_id: i32,
    pub transfer_date: NaiveDate,
    pub carbonation_vol: Decimal,
}

impl From<bright_tank_logs::Model> for BrightTankLogResponse {
    fn from(m: bright_tank_logs::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            vessel_id: m.vessel_id,
            transfer_date: m.transfer_date,
            carbonation_vol: m.carbonation_vol,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DryHoppingLogResponse {
    pub id: i32,
    pub batch_id: i32,
    pub lot_id: i32,
    pub amount: Decimal,
    pub addition_date: NaiveDate,
}

impl From<dry_hopping_logs::Model> for DryHoppingLogResponse {
    fn from(m: dry_hopping_logs::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            lot_id: m.lot_id,
            amount: m.amount,
            addition_date: m.addition_date,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct WasteLogResponse {
    pub id: i32,
    pub batch_id: i32,
    pub employee_id: i32,
    pub waste_date: NaiveDate,
    pub volume_lost_gallons: Decimal,
    pub reason: String,
}

impl From<waste_logs::Model> for WasteLogResponse {
    fn from(m: waste_logs::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            employee_id: m.employee_id,
            waste_date: m.waste_date,
            volume_lost_gallons: m.volume_lost_gallons,
            reason: m.reason,
        }
    }
}
