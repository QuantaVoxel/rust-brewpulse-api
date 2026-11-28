use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "recipes")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub style_id: i32,
    pub name: String,
    #[sea_orm(column_type = "Decimal(Some((4, 3)))")]
    pub target_og: Decimal,
    #[sea_orm(column_type = "Decimal(Some((4, 3)))")]
    pub target_fg: Decimal,
    #[sea_orm(column_type = "Decimal(Some((4, 2)))")]
    pub target_abv: Decimal,
    pub target_ibu: i32,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::batches::Entity")]
    Batches,
    #[sea_orm(
        belongs_to = "super::beer_styles::Entity",
        from = "Column::StyleId",
        to = "super::beer_styles::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    BeerStyles,
    #[sea_orm(has_many = "super::recipe_ingredients::Entity")]
    RecipeIngredients,
}

impl Related<super::batches::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Batches.def()
    }
}

impl Related<super::beer_styles::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::BeerStyles.def()
    }
}

impl Related<super::recipe_ingredients::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::RecipeIngredients.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
