use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "fermentation_logs")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub batch_id: i32,
    pub vessel_id: i32,
    pub log_date: DateTime,
    #[sea_orm(column_type = "Decimal(Some((5, 2)))")]
    pub temperature: Decimal,
    #[sea_orm(column_type = "Decimal(Some((4, 3)))")]
    pub gravity: Decimal,
    #[sea_orm(column_type = "Decimal(Some((3, 2)))")]
    pub ph: Decimal,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::batches::Entity",
        from = "Column::BatchId",
        to = "super::batches::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    Batches,
    #[sea_orm(
        belongs_to = "super::equipment::Entity",
        from = "Column::VesselId",
        to = "super::equipment::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    Equipment,
}

impl Related<super::batches::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Batches.def()
    }
}

impl Related<super::equipment::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Equipment.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
