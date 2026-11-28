use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 1. breweries
        manager
            .create_table(
                Table::create()
                    .table(Breweries::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Breweries::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Breweries::Name).string_len(100).not_null())
                    .col(ColumnDef::new(Breweries::Address).string_len(255).not_null())
                    .col(ColumnDef::new(Breweries::City).string_len(100).not_null())
                    .col(ColumnDef::new(Breweries::State).string_len(50).not_null())
                    .to_owned(),
            )
            .await?;

        // 2. departments
        manager
            .create_table(
                Table::create()
                    .table(Departments::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Departments::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Departments::BreweryId).integer().not_null())
                    .col(ColumnDef::new(Departments::Name).string_len(100).not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_departments_brewery_id")
                            .from(Departments::Table, Departments::BreweryId)
                            .to(Breweries::Table, Breweries::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 3. employees
        manager
            .create_table(
                Table::create()
                    .table(Employees::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Employees::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Employees::DepartmentId).integer().not_null())
                    .col(ColumnDef::new(Employees::FirstName).string_len(50).not_null())
                    .col(ColumnDef::new(Employees::LastName).string_len(50).not_null())
                    .col(ColumnDef::new(Employees::Role).string_len(100).not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_employees_department_id")
                            .from(Employees::Table, Employees::DepartmentId)
                            .to(Departments::Table, Departments::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 4. equipment_types
        manager
            .create_table(
                Table::create()
                    .table(EquipmentTypes::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(EquipmentTypes::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(EquipmentTypes::Name)
                            .string_len(50)
                            .not_null(),
                    )
                    .col(ColumnDef::new(EquipmentTypes::Description).text().not_null())
                    .to_owned(),
            )
            .await?;

        // 5. equipment
        manager
            .create_table(
                Table::create()
                    .table(Equipment::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Equipment::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Equipment::BreweryId).integer().not_null())
                    .col(ColumnDef::new(Equipment::TypeId).integer().not_null())
                    .col(ColumnDef::new(Equipment::Name).string_len(100).not_null())
                    .col(
                        ColumnDef::new(Equipment::CapacityGallons)
                            .decimal_len(10, 2)
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_equipment_brewery_id")
                            .from(Equipment::Table, Equipment::BreweryId)
                            .to(Breweries::Table, Breweries::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_equipment_type_id")
                            .from(Equipment::Table, Equipment::TypeId)
                            .to(EquipmentTypes::Table, EquipmentTypes::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 6. maintenance_logs
        manager
            .create_table(
                Table::create()
                    .table(MaintenanceLogs::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(MaintenanceLogs::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(MaintenanceLogs::EquipmentId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(MaintenanceLogs::EmployeeId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(MaintenanceLogs::MaintenanceDate)
                            .date()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(MaintenanceLogs::Description)
                            .text()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(MaintenanceLogs::Cost)
                            .decimal_len(10, 2)
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_maintenance_logs_equipment_id")
                            .from(MaintenanceLogs::Table, MaintenanceLogs::EquipmentId)
                            .to(Equipment::Table, Equipment::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_maintenance_logs_employee_id")
                            .from(MaintenanceLogs::Table, MaintenanceLogs::EmployeeId)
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
            .drop_table(Table::drop().table(MaintenanceLogs::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Equipment::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(EquipmentTypes::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Employees::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Departments::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Breweries::Table).if_exists().to_owned())
            .await
    }
}

#[derive(Iden)]
pub enum Breweries {
    Table,
    Id,
    Name,
    Address,
    City,
    State,
}

#[derive(Iden)]
pub enum Departments {
    Table,
    Id,
    BreweryId,
    Name,
}

#[derive(Iden)]
pub enum Employees {
    Table,
    Id,
    DepartmentId,
    FirstName,
    LastName,
    Role,
}

#[derive(Iden)]
pub enum EquipmentTypes {
    Table,
    Id,
    Name,
    Description,
}

#[derive(Iden)]
pub enum Equipment {
    Table,
    Id,
    BreweryId,
    TypeId,
    Name,
    CapacityGallons,
}

#[derive(Iden)]
pub enum MaintenanceLogs {
    Table,
    Id,
    EquipmentId,
    EmployeeId,
    MaintenanceDate,
    Description,
    Cost,
}
