# AI Development Guidelines & Rules

> Language: English
> Scope: Backend API-only service (`brewery-backend`) built with Salvo + SeaORM + PostgreSQL.

## 0. Project Documentation (`docs/`)

Before designing, migrating, or implementing new features, consult the project documentation in [`docs/`](./docs):

- [Database Overview](./docs/OVERVIEW.md) — Domain overview of the 32-table Brewery Production Database, modules, relationships, and traceability goals.
- [Database Schema (DBML)](./docs/SCHEME.dbml) — Authoritative DBML schema (32 tables, 159 fields, 37 foreign keys).
- [Product Requirements (PRD)](./docs/PRD.md) — Product goals, personas, functional & non-functional requirements across all 8 modules.
- [System Architecture](./docs/ARCHITECURE.md) — Tech stack, request flow, codebase layering, ER module diagram, and transactional/security patterns.
- [Implementation Plan](./docs/PLAN.md) — Phased implementation roadmap (Phases 0–7) from the auth baseline to full domain APIs and tests.
- [API Documentation](./docs/API_DOCS.md) — REST API specification, `/api/v1` conventions, pagination/filtering/error formats, and endpoint reference.

---

## 1. Salvo Framework Overview

Salvo is a Rust-based web framework focused on simplicity, efficiency, and usability. Key concepts include Router, Handler, Middleware, Request, Response, and Depot.

### Key Concepts

1. **Router**:
   - Create with `Router::new()`.
   - Define paths with `path()` or `with_path()`.
   - Use HTTP methods like `get()`, `post()`, `patch()`, `delete()`.
   - Support for path parameters (e.g., `{id}`).
   - Filters like `filters::path()`, `filters::get()` can be added.
   - Add middleware with `hoop()`.

2. **Handler**:
   - Use `#[handler]` macro for easy definition.
   - Optional parameters include `Request`, `Depot`, `FlowCtrl`.
   - Return types must implement `Writer` trait (e.g., `&str`, `String`, `Result<T, E>`).

3. **Middleware**:
   - Implement `Handler` trait.
   - Use `hoop()` to add middleware to `Router` or `Service`.
   - Control execution flow with `FlowCtrl`, e.g., `ctrl.skip_rest()`.

4. **Request**:
   - Get path parameters with `req.param::<T>("param_name")`.
   - Use `req.query::<T>("query_name")` for query parameters.
   - Parse form or JSON with `req.form::<T>("name").await` or `req.parse_json::<T>().await`.
   - Extract data into structures with `req.extract()`.

5. **Response**:
   - Render responses with `res.render()`.
   - Return types like `Text::Plain()`, `Text::Html()`, `Json()`.
   - Set status with `res.status_code()` or `StatusError`.
   - Use `Redirect::found()` for redirection.

6. **Depot**:
   - Store temporary data between middleware and handlers with methods like `depot.insert()` and `depot.get_typed::<T>()`.

7. **Extractors**:
   - Use `#[salvo(extract(...))]` annotations to map request data to structures.

### Core Features & Architecture

- **OpenAPI Support**: Auto-generate docs with `#[endpoint]` macro and serve via `/api-doc/openapi.json` & `/scalar`.
- **Routing**: Flat or tree-like route structure supported.
- **Middleware**: Middleware is a Handler added to Router, Service, or Catcher. `FlowCtrl` allows skipping handlers or middleware.
- **Error Handling**: Handlers return `Result<T, E>` where `T` and `E` implement `Writer` Trait. Custom errors are handled via `AppError` (`src/error.rs`).
- **Deployment**: Compile Salvo apps into a single executable for easy deployment.

### Project Structure

```text
brewery-backend/
├── .env.example        # Environment variable template (copy to .env)
├── docs/               # OVERVIEW.md, SCHEME.dbml, PRD.md, ARCHITECURE.md, PLAN.md, API_DOCS.md
├── migration/          # SeaORM database migrations
└── src/
    ├── config/         # Environment configuration (dotenvy + Figment)
    ├── db/             # SeaORM connection pool
    ├── dtos/           # Request/response/filter DTOs (ToSchema, ToParameters, Validate)
    ├── entities/       # SeaORM entities & relations
    ├── handlers/       # Thin Salvo #[endpoint] HTTP handlers
    ├── hoops/          # Salvo middleware (JWT auth, CORS)
    ├── routers/        # Pure Salvo Router trees & OpenAPI/Scalar mounting
    ├── services/       # Business logic & SeaORM persistence
    ├── utils/          # Password hashing & validation helpers
    ├── error.rs        # Unified AppError
    └── main.rs         # Server bootstrap & graceful shutdown
```

### Standard JSON Response Format

```rust
use serde::Serialize;

#[derive(Serialize)]
pub struct JsonResponse<T> {
    pub code: i32,
    pub message: String,
    pub data: T,
}
```

---

## 2. Backend API-Only Rules

- **No Frontend / Templates**: This repository is a JSON REST API backend only. Do not add HTML templates (`rinja`, `askama`), static asset folders (`views/`, `assets/`), or `serve-static` routes.
- **OpenAPI First**: Prefer `#[endpoint]` over `#[handler]` for API routes and derive `ToSchema` on request/response DTOs so `/api-doc/openapi.json` and `/scalar` stay accurate.
- **Follow `docs/` Contracts**: Match table/column definitions in [SCHEME.dbml](./docs/SCHEME.dbml), endpoint shapes in [API_DOCS.md](./docs/API_DOCS.md), and transactional rules in [ARCHITECURE.md](./docs/ARCHITECURE.md) & [PLAN.md](./docs/PLAN.md).

---

## 3. General Backend & Security Best Practices

- **Error Handling**: `AppError` handles various error types: Public, Internal, HttpStatus, SqlxError, Validation. Log errors with `tracing` and return appropriate HTTP status codes.
- **Database Operations**: Use async DB operations via SQLx or SeaORM. Paginate with `LIMIT` and `OFFSET`.
- **Password Handling**: Use bcrypt or Argon2 for password hashing.
- **Input Validation**: Use `validator` crate for validating and sanitizing inputs.

---

## 4. SeaORM Guidelines & Operations

### 1. Entity Definition

```rust
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub name: String,
    pub created_at: DateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
```

### 2. Common Operations

#### Select
```rust
// Find by id
let user: Option<user::Model> = User::find_by_id(1).one(db).await?;

// Find all
let users: Vec<user::Model> = User::find().all(db).await?;

// Find with condition
let users = User::find()
    .filter(user::Column::Name.contains("John"))
    .all(db).await?;
```

#### Insert
```rust
use sea_orm::Set;

let user = user::ActiveModel {
    name: Set("New User".to_owned()),
    ..Default::default()
};
let res = user.insert(db).await?;
```

#### Update
```rust
use sea_orm::Set;

let mut user: user::ActiveModel = User::find_by_id(1)
    .one(db)
    .await?
    .unwrap()
    .into();
user.name = Set("New Name".to_owned());
let user: user::Model = user.update(db).await?;
```

#### Delete
```rust
let user: user::Model = User::find_by_id(1).one(db).await?.unwrap();
user.delete(db).await?;
```

### 3. Relationships

#### One-to-One
```rust
let (post, user) = Post::find_by_id(1)
    .find_also_related(User)
    .one(db)
    .await?;
```

#### One-to-Many
```rust
let (user, posts) = User::find_by_id(1)
    .find_with_related(Post)
    .all(db)
    .await?;
```

#### Many-to-Many
```rust
let (post, categories) = Post::find_by_id(1)
    .find_with_related(Category)
    .all(db)
    .await?;
```

### 4. Pagination
```rust
let paginator = User::find().paginate(db, 10);
let num_pages = paginator.num_pages().await?;
let users = paginator.fetch_page(0).await?;
```

### 5. SeaORM CLI Usage

```bash
# Installation
cargo install sea-orm-cli

# Generate Entities
sea-orm-cli generate entity \
    -u postgres://user:pass@localhost/db \
    -o src/entities

# Migration Commands
sea-orm-cli migrate init
sea-orm-cli migrate generate create_users_table
sea-orm-cli migrate up
sea-orm-cli migrate down
sea-orm-cli migrate status
```

### 6. SeaORM Best Practices
- Use connection pools (e.g., `sqlx::Pool` / `sea_orm::DatabaseConnection`).
- Implement `ActiveModelBehavior` for custom validation / hooks.
- Use transactions for atomic operations.
- Leverage `async`/`await` across all database operations.
- Use `Column` enums for type-safe queries.
- Implement proper error handling with `DbErr`.

### 7. Query Building
```rust
use sea_orm::{JoinType, QuerySelect};

User::find()
    .select_only()
    .column(user::Column::Name)
    .column_as(post::Column::Id.count(), "post_count")
    .join(JoinType::LeftJoin, user::Relation::Posts.def())
    .group_by(user::Column::Id)
    .having(post::Column::Id.count().gt(5))
    .order_by_asc(user::Column::Name)
    .into_model::<UserWithPostCount>()
    .all(db)
    .await?
```

### 8. JSON Operations
```rust
// Convert to JSON
let json = user.into_json();

// Query as JSON
let users_json = User::find()
    .into_json()
    .all(db)
    .await?;
```

### 9. Streaming
```rust
use futures::TryStreamExt;

let mut stream = User::find()
    .stream(db)
    .await?;

while let Some(user) = stream.try_next().await? {
    println!("User: {:?}", user);
}
```
