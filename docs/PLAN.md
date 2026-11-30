# Implementation Plan (`PLAN.md`)

## 1. Current State Baseline

The project (`brewery-backend`) has already established:
- Salvo `0.94.0` API-only server with OpenAPI (`oapi`) and Scalar UI (`/scalar`, `/api-doc/openapi.json`).
- SeaORM `1.x` + PostgreSQL connection pool (`src/db/mod.rs`) and migration crate (`migration/`).
- JWT authentication (`src/hoops/jwt.rs`), CORS (`src/hoops/cors.rs`), Argon2 password hashing (`src/utils/mod.rs`), `AppError` (`src/error.rs`), and Figment config (`src/config/mod.rs`).
- Initial `users` table migration, entity, `/api/login`, and `/api/users` CRUD endpoints.

The goal of this plan is to implement all **32 Brewery Production Database tables** from [SCHEME.dbml](./SCHEME.dbml), their **37 foreign-key relationships**, full `/api/v1/*` CRUD + nested REST endpoints, transactional workflows, and glass-to-soil traceability.

---

## Phase 0: Core API Standards & Crate Preparation

- [x] **Dependencies**: Enable `with-rust_decimal` and `with-chrono` (or `with-time`) in `sea-orm`, plus `rust_decimal` (with `serde` & `oapi` schema support) and `chrono` / `time` serialization for `DATE` and `TIMESTAMP` fields.
- [x] **Error Mapping Hardening (`src/error.rs`)**:
  - Map `AppError::Validation` and `AppError::HttpParse` to `400 Bad Request`.
  - Map missing records (`NotFound` / `DbErr::RecordNotFound`) to `404 Not Found`.
  - Map PostgreSQL unique / FK constraint violations (`23505`, `23503`, `23514`) to `409 Conflict` / `400 Bad Request` with safe messages.
- [x] **Shared Pagination & Response DTOs (`src/dtos/`)**:
  - Create generic `PaginatedResponse<T>` (`data`, `total`, `page`, `per_page`, `total_pages`).
  - Create reusable `PaginationQuery` (`page`, `per_page`, `sort`) extractor and safe column-sorting helper.
- [x] **API Versioning Router (`src/routers/mod.rs`)**:
  - Mount `/api/v1` group protected by `hoops::auth_hoop(&config::get().jwt)`.
  - Keep existing `/api/login` and `/api/users` (or alias under `/api/v1/auth/login` & `/api/v1/users` if desired).
- [x] **Health Check Endpoint**: Add `GET /health` checking DB pool connectivity (`SELECT 1`).

**Exit Criteria**: `cargo check` passes with `Decimal` and `Date`/`DateTime` types; `400`/`404`/`409` error responses and `PaginatedResponse<T>` are documented in Scalar.

---

## Phase 1: Schema Migrations & SeaORM Entities (All 32 Tables)

Create ordered SeaORM migrations in `migration/src/` mirroring [SCHEME.dbml](./SCHEME.dbml) exactly, with `INTEGER` identity primary keys, foreign keys, `CHECK` constraints, and FK indexes:

- [x] **Migration 002 — Operations & Assets**: `breweries`, `departments`, `employees`, `equipment_types`, `equipment`, `maintenance_logs`.
- [x] **Migration 003 — Inventory & Suppliers**: `ingredient_categories`, `ingredients`, `suppliers`, `inventory_lots`.
- [x] **Migration 004 — Recipes & Yeast**: `beer_styles`, `recipes`, `recipe_ingredients`, `yeast_strains`, `yeast_generations`.
- [x] **Migration 005 — Production & Cellar**: `batches`, `brewhouse_logs`, `fermentation_logs`, `dry_hopping_logs`, `bright_tank_logs`, `waste_logs`.
- [x] **Migration 006 — Quality & Sensory**: `quality_parameters`, `lab_tests`, `sensory_panels`, `sensory_results`.
- [x] **Migration 007 — Packaging, Sales & Shipments**: `packaging_types`, `packaging_runs`, `packaged_inventory`, `customers`, `sales_orders`, `sales_order_items`, `shipments`.
- [x] **Migration 008 — Indexes & Check Constraints**:
  - B-tree indexes on all 37 FK columns (especially `batch_id`, `vessel_id`, `ingredient_id`, `lot_id`, `order_id`, `packaged_inventory_id`).
  - Check constraints: positive `capacity_gallons`, `volume_gallons`, `amount`, `quantity_received`, `quantity_packaged`, `quantity_ordered`, `unit_price >= 0`, `cost >= 0`, `quantity_available >= 0`, `expiration_date >= received_date`, valid `sensory_results` scores.
- [x] **Entity Generation**: Generate/write SeaORM entities in `src/entities/` with complete `Relation` enums and `Related<T>` implementations.

**Exit Criteria**: `sea-orm-cli migrate up` and `migrate down` succeed cleanly against PostgreSQL; all 32 entities compile cleanly.

---

## Phase 2: Core Operations, Staffing & Asset APIs

Implement routers & `#[endpoint]` CRUD + nested routes for:
- [x] `/api/v1/breweries` (nested: `/departments`, `/equipment`)
- [x] `/api/v1/departments` (filter: `brewery_id`; nested: `/employees`)
- [x] `/api/v1/employees` (filter: `department_id`; nested: `/maintenance-logs`, `/lab-tests`, `/sensory-results`, `/waste-logs`)
- [x] `/api/v1/equipment-types` (nested: `/equipment`)
- [x] `/api/v1/equipment` (filters: `brewery_id`, `type_id`; nested: `/fermentation-logs`, `/bright-tank-logs`, `/maintenance-logs`)
- [x] `/api/v1/maintenance-logs` (filters: `equipment_id`, `employee_id`, date range)

**Exit Criteria**: Full CRUD + filtering + nested list endpoints visible in `/scalar` and tested.

---

## Phase 3: Inventory, Suppliers, Recipes & Yeast APIs

Implement routers & `#[endpoint]` CRUD + domain validations for:
- [x] `/api/v1/ingredient-categories` (nested: `/ingredients`)
- [x] `/api/v1/ingredients` (filter: `category_id`; nested: `/inventory-lots`, `/recipe-ingredients`)
- [x] `/api/v1/suppliers` (nested: `/inventory-lots`)
- [x] `/api/v1/inventory-lots` (filters: `ingredient_id`, `supplier_id`, `expiring_before`, `fifo`; default FIFO sorting option by `received_date` / `expiration_date`; nested: `/dry-hopping-logs`, plus `/expiring?before=`)
- [x] `/api/v1/beer-styles` (nested: `/recipes`)
- [x] `/api/v1/recipes` (filter: `style_id`; nested: `/batches`, `/recipe-ingredients`)
- [x] `/api/v1/recipe-ingredients` (filters: `recipe_id`, `ingredient_id`)
- [x] `/api/v1/yeast-strains` (nested: `/yeast-generations`)
- [x] `/api/v1/yeast-generations` (filter: `yeast_strain_id`; nested: `/batches`)

**Exit Criteria**: Recipe BOM management, FIFO lot queries, and yeast generation tracking verified.

---

## Phase 4: Production Execution & Cellar Telemetry APIs

Implement the central `batches` hub and all production/cellar logging endpoints:
- [x] `/api/v1/batches` (filters: `recipe_id`, `yeast_generation_id`, date range; nested: `/brewhouse-logs`, `/fermentation-logs`, `/dry-hopping-logs`, `/bright-tank-logs`, `/waste-logs`, `/lab-tests`, `/sensory-panels`, `/packaging-runs`)
- [x] `/api/v1/brewhouse-logs` (filter: `batch_id`)
- [x] `/api/v1/fermentation-logs` (filters: `batch_id`, `vessel_id`, date range; support batch/IoT ingestion endpoint `POST /api/v1/fermentation-logs/bulk` if needed)
- [x] `/api/v1/dry-hopping-logs` (filters: `batch_id`, `lot_id`)
- [x] `/api/v1/bright-tank-logs` (filters: `batch_id`, `vessel_id`)
- [x] `/api/v1/waste-logs` (filters: `batch_id`, `employee_id`)

**Exit Criteria**: Batch lifecycle logs and IoT-friendly fermentation telemetry endpoints verified.

---

## Phase 5: Quality Assurance & Sensory Evaluation APIs

Implement QA parameter thresholds, lab tests, and tasting panels:
- [x] `/api/v1/quality-parameters` (nested: `/lab-tests`)
- [x] `/api/v1/lab-tests` (filters: `batch_id`, `parameter_id`, `tester_id`, `passed`):
  - Auto-compute or validate `passed` against `quality_parameters.min_acceptable` and `max_acceptable` if omitted or flagged.
- [x] `/api/v1/sensory-panels` (filter: `batch_id`; nested: `/sensory-results`)
- [x] `/api/v1/sensory-results` (filters: `panel_id`, `employee_id`):
  - Optionally recalculate `sensory_panels.overall_rating` inside a transaction when results are added/updated/deleted.

**Exit Criteria**: Lab pass/fail evaluation and sensory panel aggregation verified.

---

## Phase 6: Packaging, Sales Orders & Shipments APIs

Implement packaging runs, transactional inventory adjustments, and sales logistics:
- [x] `/api/v1/packaging-types` (nested: `/packaging-runs`)
- [x] `/api/v1/packaging-runs` (filters: `batch_id`, `packaging_type_id`; nested: `/packaged-inventories`):
  - Support transactional creation/allocation into `packaged_inventory`.
- [x] `/api/v1/packaged-inventory` (filters: `packaging_run_id`, `warehouse_location`, `in_stock`)
- [x] `/api/v1/customers` (nested: `/sales-orders`)
- [x] `/api/v1/sales-orders` (filter: `customer_id`; nested: `/items`, `/shipments`):
  - Transactional order creation with line items that verifies & decrements `packaged_inventory.quantity_available` atomically and computes `total_amount`.
- [x] `/api/v1/sales-order-items` (filters: `order_id`, `packaged_inventory_id`) — transactional stock adjustment on create/update/delete.
- [x] `/api/v1/shipments` (filters: `order_id`, `carrier`)

**Exit Criteria**: Concurrent order placement cannot oversell `packaged_inventory.quantity_available`.

---

## Phase 7: Glass-to-Soil Traceability, Audits & Verification

- [ ] **Traceability Endpoints**:
  - `GET /api/v1/batches/{batchId}/trace` — full forward/backward trace (recipe, style, yeast, logs, hop lots + suppliers, QA, waste, packaging).
  - `GET /api/v1/packaged-inventory/{packagedInventoryId}/trace` — glass-to-soil trace starting from a packaged lot ID.
- [ ] **Operational Audit Endpoints**:
  - `GET /api/v1/batches/{batchId}/audit` — target recipe metrics vs. brewhouse, fermentation, and lab actuals + waste summary.
  - `GET /api/v1/inventory-lots/expiring` — FIFO expiry watch list.
- [ ] **Automated Test Suite**:
  - Salvo `TestClient` integration tests for auth, validation errors (`400`), missing resources (`404`), CRUD, transactional inventory decrement/rollback, and batch traceability.
- [ ] **Final Verification**:
  - Run `cargo clippy`, `cargo test`, and inspect `/api-doc/openapi.json` & `/scalar` completeness.
