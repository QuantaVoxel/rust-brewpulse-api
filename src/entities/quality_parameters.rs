use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "quality_parameters")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub name: String,
    #[sea_orm(column_type = "Decimal(Some((10, 4)))")]
    pub min_acceptable: Decimal,
    #[sea_orm(column_type = "Decimal(Some((10, 4)))")]
    pub max_acceptable: Decimal,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::lab_tests::Entity")]
    LabTests,
}

impl Related<super::lab_tests::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::LabTests.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
