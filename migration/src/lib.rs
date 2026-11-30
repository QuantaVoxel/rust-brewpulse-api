pub use sea_orm_migration::prelude::*;

mod m20220101_000001_create_table;
mod m20250101_000002_operations_and_assets;
mod m20250101_000003_inventory_and_suppliers;
mod m20250101_000004_recipes_and_yeast;
mod m20250101_000005_production_and_cellar;
mod m20250101_000006_quality_and_sensory;
mod m20250101_000007_packaging_sales_shipments;
mod m20250101_000008_indexes_and_constraints;
mod m20250101_000009_user_roles_and_access;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_create_table::Migration),
            Box::new(m20250101_000002_operations_and_assets::Migration),
            Box::new(m20250101_000003_inventory_and_suppliers::Migration),
            Box::new(m20250101_000004_recipes_and_yeast::Migration),
            Box::new(m20250101_000005_production_and_cellar::Migration),
            Box::new(m20250101_000006_quality_and_sensory::Migration),
            Box::new(m20250101_000007_packaging_sales_shipments::Migration),
            Box::new(m20250101_000008_indexes_and_constraints::Migration),
            Box::new(m20250101_000009_user_roles_and_access::Migration),
        ]
    }
}
