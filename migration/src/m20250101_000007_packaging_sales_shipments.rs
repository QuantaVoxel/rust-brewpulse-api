use sea_orm_migration::prelude::*;

use crate::m20250101_000005_production_and_cellar::Batches;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 1. packaging_types
        manager
            .create_table(
                Table::create()
                    .table(PackagingTypes::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(PackagingTypes::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(PackagingTypes::Name)
                            .string_len(50)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(PackagingTypes::VolumeOunces)
                            .decimal_len(6, 2)
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await?;

        // 2. packaging_runs
        manager
            .create_table(
                Table::create()
                    .table(PackagingRuns::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(PackagingRuns::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(PackagingRuns::BatchId).integer().not_null())
                    .col(
                        ColumnDef::new(PackagingRuns::PackagingTypeId)
                            .integer()
                            .not_null(),
                    )
                    .col(ColumnDef::new(PackagingRuns::RunDate).date().not_null())
                    .col(
                        ColumnDef::new(PackagingRuns::QuantityPackaged)
                            .integer()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_packaging_runs_batch_id")
                            .from(PackagingRuns::Table, PackagingRuns::BatchId)
                            .to(Batches::Table, Batches::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_packaging_runs_packaging_type_id")
                            .from(PackagingRuns::Table, PackagingRuns::PackagingTypeId)
                            .to(PackagingTypes::Table, PackagingTypes::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 3. packaged_inventory
        manager
            .create_table(
                Table::create()
                    .table(PackagedInventory::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(PackagedInventory::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(PackagedInventory::PackagingRunId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(PackagedInventory::WarehouseLocation)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(PackagedInventory::QuantityAvailable)
                            .integer()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_packaged_inventory_packaging_run_id")
                            .from(PackagedInventory::Table, PackagedInventory::PackagingRunId)
                            .to(PackagingRuns::Table, PackagingRuns::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 4. customers
        manager
            .create_table(
                Table::create()
                    .table(Customers::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Customers::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Customers::Name).string_len(100).not_null())
                    .col(
                        ColumnDef::new(Customers::ContactEmail)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Customers::ShippingAddress)
                            .string_len(255)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Customers::BillingAddress)
                            .string_len(255)
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await?;

        // 5. sales_orders
        manager
            .create_table(
                Table::create()
                    .table(SalesOrders::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(SalesOrders::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(SalesOrders::CustomerId)
                            .integer()
                            .not_null(),
                    )
                    .col(ColumnDef::new(SalesOrders::OrderDate).date().not_null())
                    .col(
                        ColumnDef::new(SalesOrders::TotalAmount)
                            .decimal_len(10, 2)
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_sales_orders_customer_id")
                            .from(SalesOrders::Table, SalesOrders::CustomerId)
                            .to(Customers::Table, Customers::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 6. sales_order_items
        manager
            .create_table(
                Table::create()
                    .table(SalesOrderItems::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(SalesOrderItems::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(SalesOrderItems::OrderId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(SalesOrderItems::PackagedInventoryId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(SalesOrderItems::QuantityOrdered)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(SalesOrderItems::UnitPrice)
                            .decimal_len(10, 2)
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_sales_order_items_order_id")
                            .from(SalesOrderItems::Table, SalesOrderItems::OrderId)
                            .to(SalesOrders::Table, SalesOrders::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_sales_order_items_packaged_inventory_id")
                            .from(
                                SalesOrderItems::Table,
                                SalesOrderItems::PackagedInventoryId,
                            )
                            .to(PackagedInventory::Table, PackagedInventory::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 7. shipments
        manager
            .create_table(
                Table::create()
                    .table(Shipments::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Shipments::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Shipments::OrderId).integer().not_null())
                    .col(ColumnDef::new(Shipments::ShipDate).date().not_null())
                    .col(
                        ColumnDef::new(Shipments::TrackingNumber)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Shipments::Carrier)
                            .string_len(100)
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_shipments_order_id")
                            .from(Shipments::Table, Shipments::OrderId)
                            .to(SalesOrders::Table, SalesOrders::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Shipments::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(SalesOrderItems::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(SalesOrders::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(Table::drop().table(Customers::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(PackagedInventory::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(PackagingRuns::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(PackagingTypes::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await
    }
}

#[derive(Iden)]
pub enum PackagingTypes {
    Table,
    Id,
    Name,
    VolumeOunces,
}

#[derive(Iden)]
pub enum PackagingRuns {
    Table,
    Id,
    BatchId,
    PackagingTypeId,
    RunDate,
    QuantityPackaged,
}

#[derive(Iden)]
pub enum PackagedInventory {
    Table,
    Id,
    PackagingRunId,
    WarehouseLocation,
    QuantityAvailable,
}

#[derive(Iden)]
pub enum Customers {
    Table,
    Id,
    Name,
    ContactEmail,
    ShippingAddress,
    BillingAddress,
}

#[derive(Iden)]
pub enum SalesOrders {
    Table,
    Id,
    CustomerId,
    OrderDate,
    TotalAmount,
}

#[derive(Iden)]
pub enum SalesOrderItems {
    Table,
    Id,
    OrderId,
    PackagedInventoryId,
    QuantityOrdered,
    UnitPrice,
}

#[derive(Iden)]
pub enum Shipments {
    Table,
    Id,
    OrderId,
    ShipDate,
    TrackingNumber,
    Carrier,
}
