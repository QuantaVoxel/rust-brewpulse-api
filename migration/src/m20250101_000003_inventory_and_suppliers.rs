use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 1. ingredient_categories
        manager
            .create_table(
                Table::create()
                    .table(IngredientCategories::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(IngredientCategories::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(IngredientCategories::Name)
                            .string_len(50)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(IngredientCategories::Description)
                            .text()
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await?;

        // 2. ingredients
        manager
            .create_table(
                Table::create()
                    .table(Ingredients::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Ingredients::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Ingredients::CategoryId).integer().not_null())
                    .col(
                        ColumnDef::new(Ingredients::Name)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Ingredients::UnitOfMeasure)
                            .string_len(20)
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_ingredients_category_id")
                            .from(Ingredients::Table, Ingredients::CategoryId)
                            .to(IngredientCategories::Table, IngredientCategories::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 3. suppliers
        manager
            .create_table(
                Table::create()
                    .table(Suppliers::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Suppliers::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Suppliers::Name).string_len(100).not_null())
                    .col(
                        ColumnDef::new(Suppliers::ContactName)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(ColumnDef::new(Suppliers::Email).string_len(100).not_null())
                    .col(ColumnDef::new(Suppliers::Phone).string_len(50).not_null())
                    .to_owned(),
            )
            .await?;

        // 4. inventory_lots
        manager
            .create_table(
                Table::create()
                    .table(InventoryLots::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(InventoryLots::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(InventoryLots::IngredientId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryLots::SupplierId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryLots::LotNumber)
                            .string_len(100)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryLots::QuantityReceived)
                            .decimal_len(12, 2)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryLots::ReceivedDate)
                            .date()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryLots::ExpirationDate)
                            .date()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_inventory_lots_ingredient_id")
                            .from(InventoryLots::Table, InventoryLots::IngredientId)
                            .to(Ingredients::Table, Ingredients::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_inventory_lots_supplier_id")
                            .from(InventoryLots::Table, InventoryLots::SupplierId)
                            .to(Suppliers::Table, Suppliers::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(InventoryLots::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Suppliers::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Ingredients::Table).if_exists().to_owned())
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(IngredientCategories::Table)
                    .if_exists()
                    .to_owned(),
            )
            .await
    }
}

#[derive(Iden)]
pub enum IngredientCategories {
    Table,
    Id,
    Name,
    Description,
}

#[derive(Iden)]
pub enum Ingredients {
    Table,
    Id,
    CategoryId,
    Name,
    UnitOfMeasure,
}

#[derive(Iden)]
pub enum Suppliers {
    Table,
    Id,
    Name,
    ContactName,
    Email,
    Phone,
}

#[derive(Iden)]
pub enum InventoryLots {
    Table,
    Id,
    IngredientId,
    SupplierId,
    LotNumber,
    QuantityReceived,
    ReceivedDate,
    ExpirationDate,
}
