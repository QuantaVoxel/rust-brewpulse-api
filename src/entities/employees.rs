use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "employees")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub department_id: i32,
    pub first_name: String,
    pub last_name: String,
    pub role: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::departments::Entity",
        from = "Column::DepartmentId",
        to = "super::departments::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    Departments,
    #[sea_orm(has_many = "super::lab_tests::Entity")]
    LabTests,
    #[sea_orm(has_many = "super::maintenance_logs::Entity")]
    MaintenanceLogs,
    #[sea_orm(has_many = "super::sensory_results::Entity")]
    SensoryResults,
    #[sea_orm(has_many = "super::waste_logs::Entity")]
    WasteLogs,
}

impl Related<super::departments::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Departments.def()
    }
}

impl Related<super::lab_tests::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::LabTests.def()
    }
}

impl Related<super::maintenance_logs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::MaintenanceLogs.def()
    }
}

impl Related<super::sensory_results::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::SensoryResults.def()
    }
}

impl Related<super::waste_logs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WasteLogs.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
