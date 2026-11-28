use sea_orm_migration::prelude::*;

use crate::m20250101_000002_operations_and_assets::Employees;
use crate::m20250101_000005_production_and_cellar::Batches;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 1. quality_parameters
        manager
            .create_table(
                Table::create()
                    .table(QualityParameters::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(QualityParameters::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(QualityParameters::Name)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(QualityParameters::MinAcceptable)
                            .decimal_len(10, 4)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(QualityParameters::MaxAcceptable)
                            .decimal_len(10, 4)
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await?;

        // 2. lab_tests
        manager
            .create_table(
                Table::create()
                    .table(LabTests::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(LabTests::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(LabTests::BatchId).integer().not_null())
                    .col(ColumnDef::new(LabTests::ParameterId).integer().not_null())
                    .col(ColumnDef::new(LabTests::TesterId).integer().not_null())
                    .col(ColumnDef::new(LabTests::TestDate).date_time().not_null())
                    .col(
                        ColumnDef::new(LabTests::MeasuredValue)
                            .decimal_len(10, 4)
                            .not_null(),
                    )
                    .col(ColumnDef::new(LabTests::Passed).boolean().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_lab_tests_batch_id")
                            .from(LabTests::Table, LabTests::BatchId)
                            .to(Batches::Table, Batches::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_lab_tests_parameter_id")
                            .from(LabTests::Table, LabTests::ParameterId)
                            .to(QualityParameters::Table, QualityParameters::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_lab_tests_tester_id")
                            .from(LabTests::Table, LabTests::TesterId)
                            .to(Employees::Table, Employees::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 3. sensory_panels
        manager
            .create_table(
                Table::create()
                    .table(SensoryPanels::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(SensoryPanels::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(SensoryPanels::BatchId).integer().not_null())
                    .col(ColumnDef::new(SensoryPanels::PanelDate).date().not_null())
                    .col(
                        ColumnDef::new(SensoryPanels::OverallRating)
                            .decimal_len(3, 1)
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_sensory_panels_batch_id")
                            .from(SensoryPanels::Table, SensoryPanels::BatchId)
                            .to(Batches::Table, Batches::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 4. sensory_results
        manager
            .create_table(
                Table::create()
                    .table(SensoryResults::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(SensoryResults::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(SensoryResults::PanelId).integer().not_null())
                    .col(
                        ColumnDef::new(SensoryResults::EmployeeId)
                            .integer()
                            .not_null(),
                    )
                    .col(ColumnDef::new(SensoryResults::Score).integer().not_null())
                    .col(
                        ColumnDef::new(SensoryResults::AromaScore)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(SensoryResults::FlavorScore)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(SensoryResults::AppearanceScore)
                            .integer()
                            .not_null(),
                    )
                    .col(ColumnDef::new(SensoryResults::Notes).text().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_sensory_results_panel_id")
                            .from(SensoryResults::Table, SensoryResults::PanelId)
                            .to(SensoryPanels::Table, SensoryPanels::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_sensory_results_employee_id")
                            .from(SensoryResults::Table, SensoryResults::EmployeeId)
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
            .drop_table(
                Table::drop()
                    .table(SensoryResults::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(SensoryPanels::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(Table::drop().table(LabTests::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(QualityParameters::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await
    }
}

#[derive(Iden)]
pub enum QualityParameters {
    Table,
    Id,
    Name,
    MinAcceptable,
    MaxAcceptable,
}

#[derive(Iden)]
pub enum LabTests {
    Table,
    Id,
    BatchId,
    ParameterId,
    TesterId,
    TestDate,
    MeasuredValue,
    Passed,
}

#[derive(Iden)]
pub enum SensoryPanels {
    Table,
    Id,
    BatchId,
    PanelDate,
    OverallRating,
}

#[derive(Iden)]
pub enum SensoryResults {
    Table,
    Id,
    PanelId,
    EmployeeId,
    Score,
    AromaScore,
    FlavorScore,
    AppearanceScore,
    Notes,
}
