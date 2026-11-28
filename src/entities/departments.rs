use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "departments")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub brewery_id: i32,
    pub name: String,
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
    #[sea_orm(has_many = "super::employees::Entity")]
    Employees,
}

impl Related<super::breweries::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Breweries.def()
    }
}

impl Related<super::employees::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Employees.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
