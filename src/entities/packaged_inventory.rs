use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "packaged_inventory")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub packaging_run_id: i32,
    pub warehouse_location: String,
    pub quantity_available: i32,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::packaging_runs::Entity",
        from = "Column::PackagingRunId",
        to = "super::packaging_runs::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    PackagingRuns,
    #[sea_orm(has_many = "super::sales_order_items::Entity")]
    SalesOrderItems,
}

impl Related<super::packaging_runs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PackagingRuns.def()
    }
}

impl Related<super::sales_order_items::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::SalesOrderItems.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
