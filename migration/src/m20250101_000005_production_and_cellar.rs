use sea_orm_migration::prelude::*;

use crate::m20250101_000002_operations_and_assets::{Employees, Equipment};
use crate::m20250101_000003_inventory_and_suppliers::InventoryLots;
use crate::m20250101_000004_recipes_and_yeast::{Recipes, YeastGenerations};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 1. batches
        manager
            .create_table(
                Table::create()
                    .table(Batches::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Batches::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Batches::RecipeId).integer().not_null())
                    .col(
                        ColumnDef::new(Batches::YeastGenerationId)
                            .integer()
                            .not_null(),
                    )
                    .col(ColumnDef::new(Batches::BrewDate).date().not_null())
                    .col(
                        ColumnDef::new(Batches::VolumeGallons)
                            .decimal_len(10, 2)
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_batches_recipe_id")
                            .from(Batches::Table, Batches::RecipeId)
                            .to(Recipes::Table, Recipes::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_batches_yeast_generation_id")
                            .from(Batches::Table, Batches::YeastGenerationId)
                            .to(YeastGenerations::Table, YeastGenerations::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 2. brewhouse_logs
        manager
            .create_table(
                Table::create()
                    .table(BrewhouseLogs::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(BrewhouseLogs::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(BrewhouseLogs::BatchId).integer().not_null())
                    .col(
                        ColumnDef::new(BrewhouseLogs::MashTemperature)
                            .decimal_len(5, 2)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(BrewhouseLogs::MashPh)
                            .decimal_len(3, 2)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(BrewhouseLogs::BoilTimeMinutes)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(BrewhouseLogs::PreBoilGravity)
                            .decimal_len(4, 3)
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_brewhouse_logs_batch_id")
                            .from(BrewhouseLogs::Table, BrewhouseLogs::BatchId)
                            .to(Batches::Table, Batches::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 3. fermentation_logs
        manager
            .create_table(
                Table::create()
                    .table(FermentationLogs::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(FermentationLogs::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(FermentationLogs::BatchId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(FermentationLogs::VesselId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(FermentationLogs::LogDate)
                            .date_time()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(FermentationLogs::Temperature)
                            .decimal_len(5, 2)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(FermentationLogs::Gravity)
                            .decimal_len(4, 3)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(FermentationLogs::Ph)
                            .decimal_len(3, 2)
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_fermentation_logs_batch_id")
                            .from(FermentationLogs::Table, FermentationLogs::BatchId)
                            .to(Batches::Table, Batches::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_fermentation_logs_vessel_id")
                            .from(FermentationLogs::Table, FermentationLogs::VesselId)
                            .to(Equipment::Table, Equipment::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 4. dry_hopping_logs
        manager
            .create_table(
                Table::create()
                    .table(DryHoppingLogs::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(DryHoppingLogs::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(DryHoppingLogs::BatchId)
                            .integer()
                            .not_null(),
                    )
                    .col(ColumnDef::new(DryHoppingLogs::LotId).integer().not_null())
                    .col(
                        ColumnDef::new(DryHoppingLogs::Amount)
                            .decimal_len(10, 2)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(DryHoppingLogs::AdditionDate)
                            .date()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_dry_hopping_logs_batch_id")
                            .from(DryHoppingLogs::Table, DryHoppingLogs::BatchId)
                            .to(Batches::Table, Batches::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_dry_hopping_logs_lot_id")
                            .from(DryHoppingLogs::Table, DryHoppingLogs::LotId)
                            .to(InventoryLots::Table, InventoryLots::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 5. bright_tank_logs
        manager
            .create_table(
                Table::create()
                    .table(BrightTankLogs::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(BrightTankLogs::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(BrightTankLogs::BatchId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(BrightTankLogs::VesselId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(BrightTankLogs::TransferDate)
                            .date()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(BrightTankLogs::CarbonationVol)
                            .decimal_len(3, 2)
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_bright_tank_logs_batch_id")
                            .from(BrightTankLogs::Table, BrightTankLogs::BatchId)
                            .to(Batches::Table, Batches::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_bright_tank_logs_vessel_id")
                            .from(BrightTankLogs::Table, BrightTankLogs::VesselId)
                            .to(Equipment::Table, Equipment::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 6. waste_logs
        manager
            .create_table(
                Table::create()
                    .table(WasteLogs::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(WasteLogs::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(WasteLogs::BatchId).integer().not_null())
                    .col(ColumnDef::new(WasteLogs::EmployeeId).integer().not_null())
                    .col(ColumnDef::new(WasteLogs::WasteDate).date().not_null())
                    .col(
                        ColumnDef::new(WasteLogs::VolumeLostGallons)
                            .decimal_len(10, 2)
                            .not_null(),
                    )
                    .col(ColumnDef::new(WasteLogs::Reason).text().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_waste_logs_batch_id")
                            .from(WasteLogs::Table, WasteLogs::BatchId)
                            .to(Batches::Table, Batches::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_waste_logs_employee_id")
                            .from(WasteLogs::Table, WasteLogs::EmployeeId)
                            .to(Employees::Table, Employees::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(WasteLogs::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(BrightTankLogs::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(DryHoppingLogs::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(FermentationLogs::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(BrewhouseLogs::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(Table::drop().table(Batches::Table).if_exists().to_owned())
            .await
    }
}

#[derive(Iden)]
pub enum Batches {
    Table,
    Id,
    RecipeId,
    YeastGenerationId,
    BrewDate,
    VolumeGallons,
}

#[derive(Iden)]
pub enum BrewhouseLogs {
    Table,
    Id,
    BatchId,
    MashTemperature,
    MashPh,
    BoilTimeMinutes,
    PreBoilGravity,
}

#[derive(Iden)]
pub enum FermentationLogs {
    Table,
    Id,
    BatchId,
    VesselId,
    LogDate,
    Temperature,
    Gravity,
    Ph,
}

#[derive(Iden)]
pub enum DryHoppingLogs {
    Table,
    Id,
    BatchId,
    LotId,
    Amount,
    AdditionDate,
}

#[derive(Iden)]
pub enum BrightTankLogs {
    Table,
    Id,
    BatchId,
    VesselId,
    TransferDate,
    CarbonationVol,
}

#[derive(Iden)]
pub enum WasteLogs {
    Table,
    Id,
    BatchId,
    EmployeeId,
    WasteDate,
    VolumeLostGallons,
    Reason,
}
