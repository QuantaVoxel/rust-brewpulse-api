use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Users::Table)
                    .add_column(
                        ColumnDef::new(Users::Role)
                            .string_len(32)
                            .not_null()
                            .default("employee"),
                    )
                    .add_column(
                        ColumnDef::new(Users::IsActive)
                            .boolean()
                            .not_null()
                            .default(true),
                    )
                    .add_column(ColumnDef::new(Users::EmployeeId).integer().null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_users_employee_id")
                    .from(Users::Table, Users::EmployeeId)
                    .to(Employees::Table, Employees::Id)
                    .on_delete(ForeignKeyAction::SetNull)
                    .on_update(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_users_employee_id")
                    .table(Users::Table)
                    .col(Users::EmployeeId)
                    .to_owned(),
            )
            .await?;

        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE \"users\" ADD CONSTRAINT \"chk_users_role\" CHECK (role IN ('admin', 'employee'))",
            )
            .await?;

        let promote_admin = Query::update()
            .table(Users::Table)
            .value(Users::Role, "admin")
            .and_where(Expr::col(Users::Id).eq("cdd0e080-5bb1-4442-b6f7-2ba60dbd0555"))
            .to_owned();
        manager.exec_stmt(promote_admin).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("ALTER TABLE \"users\" DROP CONSTRAINT IF EXISTS \"chk_users_role\"")
            .await?;

        manager
            .drop_index(
                Index::drop()
                    .name("idx_users_employee_id")
                    .table(Users::Table)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_foreign_key(
                ForeignKey::drop()
                    .name("fk_users_employee_id")
                    .table(Users::Table)
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Users::Table)
                    .drop_column(Users::EmployeeId)
                    .drop_column(Users::IsActive)
                    .drop_column(Users::Role)
                    .to_owned(),
            )
            .await
    }
}

#[derive(Iden)]
enum Users {
    Table,
    Id,
    Role,
    IsActive,
    EmployeeId,
}

#[derive(Iden)]
enum Employees {
    Table,
    Id,
}
