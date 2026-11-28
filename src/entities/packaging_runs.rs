use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "packaging_runs")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub batch_id: i32,
    pub packaging_type_id: i32,
    pub run_date: Date,
    pub quantity_packaged: i32,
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
    #[sea_orm(has_many = "super::packaged_inventory::Entity")]
    PackagedInventory,
    #[sea_orm(
        belongs_to = "super::packaging_types::Entity",
        from = "Column::PackagingTypeId",
        to = "super::packaging_types::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    PackagingTypes,
}

impl Related<super::batches::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Batches.def()
    }
}

impl Related<super::packaged_inventory::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PackagedInventory.def()
    }
}

impl Related<super::packaging_types::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PackagingTypes.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
