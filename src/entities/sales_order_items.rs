use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "sales_order_items")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub order_id: i32,
    pub packaged_inventory_id: i32,
    pub quantity_ordered: i32,
    #[sea_orm(column_type = "Decimal(Some((10, 2)))")]
    pub unit_price: Decimal,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::packaged_inventory::Entity",
        from = "Column::PackagedInventoryId",
        to = "super::packaged_inventory::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    PackagedInventory,
    #[sea_orm(
        belongs_to = "super::sales_orders::Entity",
        from = "Column::OrderId",
        to = "super::sales_orders::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    SalesOrders,
}

impl Related<super::packaged_inventory::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PackagedInventory.def()
    }
}

impl Related<super::sales_orders::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::SalesOrders.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
