use salvo::oapi::ToSchema;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize, ToSchema)]
#[sea_orm(table_name = "yeast_generations")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub yeast_strain_id: i32,
    pub generation_number: i32,
    pub harvest_date: Date,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::batches::Entity")]
    Batches,
    #[sea_orm(
        belongs_to = "super::yeast_strains::Entity",
        from = "Column::YeastStrainId",
        to = "super::yeast_strains::Column::Id",
        on_update = "Cascade",
        on_delete = "Restrict"
    )]
    YeastStrains,
}

impl Related<super::batches::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Batches.def()
    }
}

impl Related<super::yeast_strains::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::YeastStrains.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
