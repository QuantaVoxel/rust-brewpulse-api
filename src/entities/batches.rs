use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "batches")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub recipe_id: i32,
    pub yeast_generation_id: i32,
    pub brew_date: Date,
    #[sea_orm(column_type = "Decimal(Some((10, 2)))")]
    pub volume_gallons: Decimal,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::brewhouse_logs::Entity")]
    BrewhouseLogs,
    #[sea_orm(has_many = "super::bright_tank_logs::Entity")]
    BrightTankLogs,
    #[sea_orm(has_many = "super::dry_hopping_logs::Entity")]
    DryHoppingLogs,
    #[sea_orm(has_many = "super::fermentation_logs::Entity")]
    FermentationLogs,
    #[sea_orm(has_many = "super::lab_tests::Entity")]
    LabTests,
    #[sea_orm(has_many = "super::packaging_runs::Entity")]
    PackagingRuns,
    #[sea_orm(
        belongs_to = "super::recipes::Entity",
        from = "Column::RecipeId",
        to = "super::recipes::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    Recipes,
    #[sea_orm(has_many = "super::sensory_panels::Entity")]
    SensoryPanels,
    #[sea_orm(has_many = "super::waste_logs::Entity")]
    WasteLogs,
    #[sea_orm(
        belongs_to = "super::yeast_generations::Entity",
        from = "Column::YeastGenerationId",
        to = "super::yeast_generations::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    YeastGenerations,
}

impl Related<super::brewhouse_logs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::BrewhouseLogs.def()
    }
}

impl Related<super::bright_tank_logs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::BrightTankLogs.def()
    }
}

impl Related<super::dry_hopping_logs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::DryHoppingLogs.def()
    }
}

impl Related<super::fermentation_logs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::FermentationLogs.def()
    }
}

impl Related<super::lab_tests::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::LabTests.def()
    }
}

impl Related<super::packaging_runs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PackagingRuns.def()
    }
}

impl Related<super::recipes::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Recipes.def()
    }
}

impl Related<super::sensory_panels::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::SensoryPanels.def()
    }
}

impl Related<super::waste_logs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WasteLogs.def()
    }
}

impl Related<super::yeast_generations::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::YeastGenerations.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
