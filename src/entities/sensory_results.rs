use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "sensory_results")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub panel_id: i32,
    pub employee_id: i32,
    pub score: i32,
    pub aroma_score: i32,
    pub flavor_score: i32,
    pub appearance_score: i32,
    #[sea_orm(column_type = "Text")]
    pub notes: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::employees::Entity",
        from = "Column::EmployeeId",
        to = "super::employees::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    Employees,
    #[sea_orm(
        belongs_to = "super::sensory_panels::Entity",
        from = "Column::PanelId",
        to = "super::sensory_panels::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    SensoryPanels,
}

impl Related<super::employees::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Employees.def()
    }
}

impl Related<super::sensory_panels::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::SensoryPanels.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
