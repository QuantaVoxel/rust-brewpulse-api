use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "ingredients")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub category_id: i32,
    pub name: String,
    pub unit_of_measure: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::ingredient_categories::Entity",
        from = "Column::CategoryId",
        to = "super::ingredient_categories::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    IngredientCategories,
    #[sea_orm(has_many = "super::inventory_lots::Entity")]
    InventoryLots,
    #[sea_orm(has_many = "super::recipe_ingredients::Entity")]
    RecipeIngredients,
}

impl Related<super::ingredient_categories::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::IngredientCategories.def()
    }
}

impl Related<super::inventory_lots::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::InventoryLots.def()
    }
}

impl Related<super::recipe_ingredients::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::RecipeIngredients.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
