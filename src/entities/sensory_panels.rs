use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "sensory_panels")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub batch_id: i32,
    pub panel_date: Date,
    #[sea_orm(column_type = "Decimal(Some((3, 1)))")]
    pub overall_rating: Decimal,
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
    #[sea_orm(has_many = "super::sensory_results::Entity")]
    SensoryResults,
}

impl Related<super::batches::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Batches.def()
    }
}

impl Related<super::sensory_results::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::SensoryResults.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
