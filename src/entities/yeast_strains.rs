use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "yeast_strains")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub name: String,
    pub supplier: String,
    #[sea_orm(column_type = "Decimal(Some((4, 2)))")]
    pub attenuation_rate: Decimal,
    pub flocculation: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::yeast_generations::Entity")]
    YeastGenerations,
}

impl Related<super::yeast_generations::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::YeastGenerations.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
