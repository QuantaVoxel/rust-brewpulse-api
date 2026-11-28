use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "lab_tests")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub batch_id: i32,
    pub parameter_id: i32,
    pub tester_id: i32,
    pub test_date: DateTime,
    #[sea_orm(column_type = "Decimal(Some((10, 4)))")]
    pub measured_value: Decimal,
    pub passed: bool,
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
    #[sea_orm(
        belongs_to = "super::employees::Entity",
        from = "Column::TesterId",
        to = "super::employees::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    Employees,
    #[sea_orm(
        belongs_to = "super::quality_parameters::Entity",
        from = "Column::ParameterId",
        to = "super::quality_parameters::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    QualityParameters,
}

impl Related<super::batches::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Batches.def()
    }
}

impl Related<super::employees::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Employees.def()
    }
}

impl Related<super::quality_parameters::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::QualityParameters.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
