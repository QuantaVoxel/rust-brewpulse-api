use sea_orm_migration::prelude::*;

use crate::m20250101_000003_inventory_and_suppliers::Ingredients;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 1. beer_styles
        manager
            .create_table(
                Table::create()
                    .table(BeerStyles::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(BeerStyles::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(BeerStyles::Name).string_len(100).not_null())
                    .col(ColumnDef::new(BeerStyles::Description).text().not_null())
                    .col(
                        ColumnDef::new(BeerStyles::Category)
                            .string_len(50)
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await?;

        // 2. recipes
        manager
            .create_table(
                Table::create()
                    .table(Recipes::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Recipes::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Recipes::StyleId).integer().not_null())
                    .col(ColumnDef::new(Recipes::Name).string_len(100).not_null())
                    .col(
                        ColumnDef::new(Recipes::TargetOg)
                            .decimal_len(4, 3)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Recipes::TargetFg)
                            .decimal_len(4, 3)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Recipes::TargetAbv)
                            .decimal_len(4, 2)
                            .not_null(),
                    )
                    .col(ColumnDef::new(Recipes::TargetIbu).integer().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_recipes_style_id")
                            .from(Recipes::Table, Recipes::StyleId)
                            .to(BeerStyles::Table, BeerStyles::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 3. recipe_ingredients
        manager
            .create_table(
                Table::create()
                    .table(RecipeIngredients::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(RecipeIngredients::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(RecipeIngredients::RecipeId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(RecipeIngredients::IngredientId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(RecipeIngredients::Amount)
                            .decimal_len(10, 2)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(RecipeIngredients::AdditionTimeMinutes)
                            .integer()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_recipe_ingredients_recipe_id")
                            .from(RecipeIngredients::Table, RecipeIngredients::RecipeId)
                            .to(Recipes::Table, Recipes::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_recipe_ingredients_ingredient_id")
                            .from(RecipeIngredients::Table, RecipeIngredients::IngredientId)
                            .to(Ingredients::Table, Ingredients::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 4. yeast_strains
        manager
            .create_table(
                Table::create()
                    .table(YeastStrains::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(YeastStrains::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(YeastStrains::Name)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(YeastStrains::Supplier)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(YeastStrains::AttenuationRate)
                            .decimal_len(4, 2)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(YeastStrains::Flocculation)
                            .string_len(50)
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await?;

        // 5. yeast_generations
        manager
            .create_table(
                Table::create()
                    .table(YeastGenerations::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(YeastGenerations::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(YeastGenerations::YeastStrainId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(YeastGenerations::GenerationNumber)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(YeastGenerations::HarvestDate)
                            .date()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_yeast_generations_yeast_strain_id")
                            .from(YeastGenerations::Table, YeastGenerations::YeastStrainId)
                            .to(YeastStrains::Table, YeastStrains::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(
                Table::drop()
                    .table(YeastGenerations::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(Table::drop().table(YeastStrains::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(RecipeIngredients::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(Table::drop().table(Recipes::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(BeerStyles::Table).if_exists().to_owned())
            .await
    }
}

#[derive(Iden)]
pub enum BeerStyles {
    Table,
    Id,
    Name,
    Description,
    Category,
}

#[derive(Iden)]
pub enum Recipes {
    Table,
    Id,
    StyleId,
    Name,
    TargetOg,
    TargetFg,
    TargetAbv,
    TargetIbu,
}

#[derive(Iden)]
pub enum RecipeIngredients {
    Table,
    Id,
    RecipeId,
    IngredientId,
    Amount,
    AdditionTimeMinutes,
}

#[derive(Iden)]
pub enum YeastStrains {
    Table,
    Id,
    Name,
    Supplier,
    AttenuationRate,
    Flocculation,
}

#[derive(Iden)]
pub enum YeastGenerations {
    Table,
    Id,
    YeastStrainId,
    GenerationNumber,
    HarvestDate,
}
