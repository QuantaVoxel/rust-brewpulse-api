use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "equipment")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub brewery_id: i32,
    pub type_id: i32,
    pub name: String,
    #[sea_orm(column_type = "Decimal(Some((10, 2)))")]
    pub capacity_gallons: Decimal,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::breweries::Entity",
        from = "Column::BreweryId",
        to = "super::breweries::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    Breweries,
    #[sea_orm(
        belongs_to = "super::equipment_types::Entity",
        from = "Column::TypeId",
        to = "super::equipment_types::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    EquipmentTypes,
    #[sea_orm(has_many = "super::bright_tank_logs::Entity")]
    BrightTankLogs,
    #[sea_orm(has_many = "super::fermentation_logs::Entity")]
    FermentationLogs,
    #[sea_orm(has_many = "super::maintenance_logs::Entity")]
    MaintenanceLogs,
}

impl Related<super::breweries::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Breweries.def()
    }
}

impl Related<super::equipment_types::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::EquipmentTypes.def()
    }
}

impl Related<super::bright_tank_logs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::BrightTankLogs.def()
    }
}

impl Related<super::fermentation_logs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::FermentationLogs.def()
    }
}

impl Related<super::maintenance_logs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::MaintenanceLogs.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
