# System Architecture (`ARCHITECURE.md`)

## 1. Overview

`brewery-backend` is a stateless, asynchronous **Rust** REST API service built with **Salvo** and **SeaORM** backed by **PostgreSQL**. It exposes JSON endpoints, OpenAPI 3.x specifications, and a Scalar API explorer while maintaining strict relational integrity across the 32-table Brewery Production Database defined in [SCHEME.dbml](./SCHEME.dbml).

---

## 2. Technology Stack

| Layer | Technology | Purpose |
| :--- | :--- | :--- |
| **Language & Runtime** | Rust (2024 edition, MSRV 1.94) + `tokio` | Async memory-safe execution and signal handling |
| **Web Framework** | `salvo` (`0.94.0`) | Routing, middleware (`hoop`), extractors, `oapi` OpenAPI generation, `Scalar` UI, `rustls`, `cors`, `jwt-auth`, `logging`, `test` |
| **ORM & Migrations** | `sea-orm` (`1.x`) + `sea-orm-migration` | Type-safe async SQL queries, entity models, relations, transactions, schema migrations |
| **Database** | PostgreSQL (`sqlx-postgres`) | Primary relational OLTP datastore with 32 production tables + `users` auth table |
| **Authentication** | `jsonwebtoken` + `argon2` + `cookie` | JWT creation/verification (Header, Query, Cookie finders) and Argon2 password hashing |
| **Validation & IDs** | `validator` + `ulid` | Struct-level request payload validation and ULID generation for system `users` |
| **Config & Logging** | `dotenvy` + `figment` + `tracing` + `tracing-appender` | `.env` / environment variable configuration and daily rotating structured logs |

---

## 3. High-Level Request Flow

```mermaid
flowchart LR
    Client["Client / IoT / Web App"] -->|HTTPS / HTTP| Listener["Salvo TcpListener (Optional Rustls)"]
    Listener --> Cors["CORS Middleware (cors_hoop)"]
    Cors --> Logger["Request Logger"]
    Logger --> Public["Public Routes (/ , /api/login, /scalar, /api-doc/openapi.json)"]
    Logger --> Auth["JWT Auth Middleware (auth_hoop)"]
    Auth --> Api["Protected /api/* & /api/v1/* Endpoints"]
    Api --> Handler["#[endpoint] Handlers (Validation + Business Logic)"]
    Handler --> SeaORM["SeaORM Pool (SEAORM_POOL)"]
    SeaORM --> PG[("PostgreSQL")]
```

---

## 4. Codebase Layering & Module Structure

```text
brewery-backend/
├── .env.example                # Environment variable template (copy to .env)
├── docs/                       # OVERVIEW.md, SCHEME.dbml, PRD.md, ARCHITECURE.md, PLAN.md, API_DOCS.md
├── migration/                  # SeaORM CLI migration crate (schema DDL, indexes, constraints, seed)
│   └── src/
└── src/
    ├── main.rs                 # Bootstrap: config, DB pool, tracing, service, TLS/TCP, graceful shutdown
    ├── error.rs                # Unified AppError -> HTTP StatusError + OpenAPI EndpointOutRegister
    ├── config/                 # dotenvy + Figment ServerConfig, DbConfig, LogConfig, JwtConfig, TlsConfig
    ├── db/                     # Global OnceLock<DatabaseConnection> pool initialization
    ├── dtos/                   # Request/response/filter DTOs (ToSchema, ToParameters, Validate)
    ├── hoops/                  # Salvo middleware: jwt.rs (auth_hoop), cors.rs (cors_hoop)
    ├── utils/                  # Password hashing/verification (Argon2) and validation helpers
    ├── entities/               # SeaORM DeriveEntityModel structs & Relations (1:1 mapping to DB tables)
    ├── services/               # Business logic, pagination/sorting, and SeaORM transactions
    ├── handlers/               # Thin #[endpoint] HTTP adapters (extract -> validate -> service)
    └── routers/                # Pure Salvo Router trees & OpenAPI/Scalar mounting
```

### Existing Core Components
- **Configuration (`src/config/mod.rs`)**: Loads `.env` via `dotenvy` and reads environment variables (`LISTEN_ADDR`, `DATABASE_URL`, `DB_*`, `JWT_*`, `LOG_*`, `TLS_*`, plus `APP_*` overrides).
- **Database Pool (`src/db/mod.rs`)**: Initializes a global `SEAORM_POOL` with configurable `max_connections`, `min_connections`, `connect_timeout`, `idle_timeout`, and `sqlx_logging`.
- **Error Handling (`src/error.rs`)**: `AppError` unifies `Salvo`, `StatusError`, `ParseError`, `anyhow::Error`, `sea_orm::DbErr`, and `validator::ValidationErrors`, mapping them to JSON `StatusError` responses and registering `400`, `404`, and `500` schemas in OpenAPI.
- **Graceful Shutdown (`src/main.rs`)**: Listens for `Ctrl+C` and `SIGTERM` and stops the server gracefully with a 60-second drain window.

---

## 5. Database & Domain Architecture

The PostgreSQL schema consists of **32 domain tables** (159 fields, 37 foreign keys) organized into **8 cohesive modules**, plus the existing `users` table for API authentication.

### Module Dependency & Relationship Map

```mermaid
flowchart TB
    subgraph Ops["1. Core Operations & Staffing"]
        breweries --> departments
        departments --> employees
    end

    subgraph Assets["2. Asset Management"]
        breweries --> equipment
        equipment_types --> equipment
        equipment --> maintenance_logs
        employees --> maintenance_logs
    end

    subgraph Inventory["3. Inventory & Suppliers"]
        ingredient_categories --> ingredients
        ingredients --> inventory_lots
        suppliers --> inventory_lots
    end

    subgraph Formulation["4. Recipes & Yeast"]
        beer_styles --> recipes
        recipes --> recipe_ingredients
        ingredients --> recipe_ingredients
        yeast_strains --> yeast_generations
    end

    subgraph Production["5. Production Execution (Hub: batches)"]
        recipes --> batches
        yeast_generations --> batches
        batches --> brewhouse_logs
        batches --> fermentation_logs
        equipment --> fermentation_logs
        batches --> dry_hopping_logs
        inventory_lots --> dry_hopping_logs
        batches --> bright_tank_logs
        equipment --> bright_tank_logs
        batches --> waste_logs
        employees --> waste_logs
    end

    subgraph QA["6. Quality & Sensory"]
        batches --> lab_tests
        quality_parameters --> lab_tests
        employees --> lab_tests
        batches --> sensory_panels
        sensory_panels --> sensory_results
        employees --> sensory_results
    end

    subgraph Sales["7. Packaging & Sales"]
        batches --> packaging_runs
        packaging_types --> packaging_runs
        packaging_runs --> packaged_inventory
        customers --> sales_orders
        sales_orders --> sales_order_items
        packaged_inventory --> sales_order_items
        sales_orders --> shipments
    end
```

### Architectural Observations from `SCHEME.dbml`
1. **Central Hub (`batches`)**: 10 foreign-key relationships converge at or radiate from `batches` (`recipe_id`, `yeast_generation_id`, plus children `brewhouse_logs`, `fermentation_logs`, `dry_hopping_logs`, `bright_tank_logs`, `waste_logs`, `lab_tests`, `sensory_panels`, `packaging_runs`). Traceability queries traverse this hub.
2. **Primary Key Strategy**:
   - Auth `users` uses `VARCHAR` ULID strings (`String`).
   - All 32 brewery domain tables in `SCHEME.dbml` use `INTEGER` (`SERIAL` / `GENERATED BY DEFAULT AS IDENTITY`, mapped to `i32` in SeaORM).
3. **Decimal Precision**:
   - Gravities (`target_og`, `target_fg`, `pre_boil_gravity`, `gravity`): `DECIMAL(4,3)`
   - pH (`mash_ph`, `ph`): `DECIMAL(3,2)`
   - Carbonation & ratings: `DECIMAL(3,2)` / `DECIMAL(3,1)`
   - ABV & attenuation: `DECIMAL(4,2)`
   - Lab measured values & thresholds: `DECIMAL(10,4)`
   - Volumes, capacities, amounts, costs, prices: `DECIMAL(10,2)` / `DECIMAL(12,2)` / `DECIMAL(6,2)`
   - Handled in Rust with `rust_decimal::Decimal` (`sea-orm` `with-rust_decimal` feature) to prevent floating-point rounding drift.

---

## 6. Key Cross-Cutting Design Decisions

### 6.1 Transactional Inventory & Order Integrity
- **Packaging Run -> Packaged Inventory**: Creating or updating a `packaging_runs` record and initializing/updating `packaged_inventory` executes inside a SeaORM `DatabaseTransaction` (`conn.transaction(...)`).
- **Sales Order Creation / Fulfillment**: Creating `sales_order_items` locks/checks `packaged_inventory.quantity_available` (`SELECT ... FOR UPDATE` or atomic conditional `UPDATE ... WHERE quantity_available >= qty`), decrements stock, and computes/updates `sales_orders.total_amount` atomically within one transaction.

### 6.2 Validation & Error Semantics
- **Request Validation**: Input DTOs derive `validator::Validate` + `salvo::oapi::ToSchema`. Validation errors map cleanly to HTTP `400 Bad Request` (updating `AppError::Validation` to return `StatusCode::BAD_REQUEST` instead of `500`, and `DbErr::RecordNotFound` / missing entities to `404 Not Found`).
- **Foreign Key & Check Constraints**: PostgreSQL enforces FK integrity (`ON DELETE RESTRICT` by default for audit preservation) and `CHECK` constraints for non-negative prices, quantities, and physical bounds.

### 6.3 Pagination, Filtering & Sorting
All collection `GET /api/v1/<resource>` endpoints share a standardized query extractor:
- `page` (default `1`, min `1`)
- `per_page` (default `20`, max `100`)
- `sort` (whitelisted column name with optional `-` prefix for descending, e.g. `-brew_date`)
- Resource-specific foreign-key filters (e.g., `?batch_id=`, `?brewery_id=`, `?style_id=`).

### 6.4 Caching & Queueing Readiness (Future Scale)
- Read-heavy reference tables (`beer_styles`, `equipment_types`, `ingredient_categories`, `packaging_types`, `quality_parameters`) are small and low-churn, making them candidates for in-memory TTL caching (`moka`) or Redis if traffic scales.
- High-frequency IoT writes (`fermentation_logs`) can be batched or buffered behind an async queue worker without changing the REST contract.

---

## 7. Security Architecture

- **Transport**: Optional native Rustls TLS (`config.tls.cert` / `config.tls.key`).
- **Authentication**: Stateless HS256 JWT tokens with configurable `expiry` (`config.jwt.expiry`). Protected routes sit behind `hoops::auth_hoop(&config::get().jwt)`.
- **Password Storage**: Argon2id salted hashes (`src/utils/mod.rs`).
- **CORS**: Configured globally on `Service` via `hoops::cors_hoop()` (lock down `AllowOrigin` per environment in production).
