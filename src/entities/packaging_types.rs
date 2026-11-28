use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "packaging_types")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub name: String,
    #[sea_orm(column_type = "Decimal(Some((6, 2)))")]
    pub volume_ounces: Decimal,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::packaging_runs::Entity")]
    PackagingRuns,
}

impl Related<super::packaging_runs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PackagingRuns.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
