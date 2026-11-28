# Product Requirements Document (PRD) — Brewery Production Backend API

## 1. Executive Summary

The **Brewery Production Backend API** (`brewery-backend`) is a Rust-based RESTful API service powering modern craft and industrial brewery operations. Built on **Salvo** and **SeaORM** with **PostgreSQL**, it provides complete digital traceability from raw ingredient procurement to finished product distribution ("glass-to-soil" traceability), covering multi-site operations, inventory FIFO control, equipment maintenance, recipe formulation, yeast lifecycle tracking, brewhouse and cellar telemetry, lab & sensory QA, packaging, and sales fulfillment.

This PRD translates the 32-table, 37-relationship schema defined in [SCHEME.dbml](./SCHEME.dbml) and [OVERVIEW.md](./OVERVIEW.md) into concrete product requirements for the API-only backend.

---

## 2. Problem Statement & Objectives

### Problem Statement
Breweries operate as both culinary craft studios and complex chemical manufacturing plants. Without a unified relational backend:
- Quality issues cannot be traced from a customer complaint back to the packaging run, batch, fermentation curve, or supplier ingredient lot.
- Raw materials expire or get used out of FIFO order due to fragmented lot tracking.
- Yeast re-pitching goes unmonitored, risking mutation and off-flavors.
- Preventative maintenance, beer losses (waste), and taxable production volumes are tracked manually across disconnected spreadsheets.

### Core Objectives
1. **End-to-End Traceability**: Trace any `packaged_inventory` item back through `packaging_runs`, `batches`, `brewhouse_logs`, `fermentation_logs`, `dry_hopping_logs`, `lab_tests`, `sensory_results`, `yeast_generations`, and `inventory_lots` to the originating `suppliers`.
2. **Operational Precision**: Enforce strict data integrity across target recipe specs, fermentation telemetry, quality parameter thresholds, and inventory stock levels.
3. **Multi-Site & IoT Readiness**: Support multiple `breweries` within one unified database and enable automated ingestion of `fermentation_logs` from IoT temperature/gravity/pH sensors.
4. **API-First Interoperability**: Provide OpenAPI 3.x / Scalar documentation (`/scalar`) and consistent REST endpoints for web/mobile clients, ERP integrations, and floor tablets.

---

## 3. Target Users & Personas

| Persona | Primary Modules Used | Key Needs |
| :--- | :--- | :--- |
| **Head Brewer / Brewmaster** | Recipes, Beer Styles, Yeast, Batches, Brewhouse & Fermentation Logs | Formulate recipes, monitor target OG/FG/ABV/IBU vs. actuals, manage yeast pitch generations. |
| **Cellar Operator** | Batches, Equipment, Fermentation Logs, Dry Hopping Logs, Bright Tank Logs, Waste Logs | Record daily gravity/temp/pH readings, dry-hop lot additions, vessel transfers, and beer loss. |
| **QA / Lab Technician** | Quality Parameters, Lab Tests, Sensory Panels, Sensory Results | Log measured lab metrics with pass/fail checks, organize tasting panels, audit off-flavors. |
| **Inventory & Purchasing Manager** | Ingredient Categories, Ingredients, Suppliers, Inventory Lots | Track supplier deliveries, expiration dates, and FIFO lot consumption. |
| **Facility / Maintenance Engineer** | Equipment Types, Equipment, Maintenance Logs | Track vessel capacities, schedule preventative upkeep, and log maintenance costs. |
| **Packaging & Warehouse Lead** | Packaging Types, Packaging Runs, Packaged Inventory, Shipments | Record packaging yields, manage warehouse stock levels, fulfill outbound shipments. |
| **Sales & Operations Manager** | Customers, Sales Orders, Sales Order Items, Waste & Cost Reports | Manage B2B/distributor orders, track fulfillment, audit margins and regulatory volumes. |
| **System Administrator** | Auth, Users, Breweries, Departments, Employees | Provision API accounts, manage brewery locations, departments, and staff roles. |

---

## 4. Functional Requirements

### 4.0 Authentication & User Management (Existing Baseline)
- **FR-0.1**: Authenticate API users via username and Argon2-hashed password (`POST /api/login`), issuing a JWT token (`jwt_token` cookie and JSON token payload).
- **FR-0.2**: Protect domain endpoints using JWT authentication middleware (`Authorization: Bearer <token>`, query `token`, or `jwt_token` cookie).
- **FR-0.3**: Manage system user accounts (`users` table with ULID primary keys) with username/password validation.

### 4.1 Core Operations & Staffing
- **FR-1.1 Breweries**: Create, read, update, and list physical brewery locations (`name`, `address`, `city`, `state`).
- **FR-1.2 Departments**: Organize staff into departments scoped to a specific brewery (`brewery_id`).
- **FR-1.3 Employees**: Manage employee records (`first_name`, `last_name`, `role`) assigned to a `department_id`, enabling attribution across maintenance, lab tests, sensory panels, and waste logs.

### 4.2 Inventory Management & Suppliers
- **FR-2.1 Categories & Ingredients**: Maintain `ingredient_categories` (`name`, `description`) and `ingredients` (`category_id`, `name`, `unit_of_measure`).
- **FR-2.2 Suppliers**: Manage vendor contact records (`name`, `contact_name`, `email`, `phone`).
- **FR-2.3 Inventory Lots (FIFO)**: Record incoming deliveries in `inventory_lots` (`ingredient_id`, `supplier_id`, `lot_number`, `quantity_received`, `received_date`, `expiration_date`), supporting queries sorted by `received_date` / `expiration_date` for FIFO picking and expiry alerts.

### 4.3 Asset Management
- **FR-3.1 Equipment Types & Equipment**: Categorize physical assets (`equipment_types`) and manage vessels/machinery (`equipment`) per brewery (`brewery_id`, `type_id`, `name`, `capacity_gallons`).
- **FR-3.2 Maintenance Logs**: Record maintenance work (`equipment_id`, `employee_id`, `maintenance_date`, `description`, `cost`) to support preventative maintenance scheduling and cost tracking.

### 4.4 Recipe Formulation & Yeast Lifecycle
- **FR-4.1 Beer Styles & Recipes**: Define standardized `beer_styles` (`name`, `description`, `category`) and target-driven `recipes` (`style_id`, `name`, `target_og`, `target_fg`, `target_abv`, `target_ibu`).
- **FR-4.2 Bill of Materials**: Map ingredients to recipes via `recipe_ingredients` (`recipe_id`, `ingredient_id`, `amount`, `addition_time_minutes`).
- **FR-4.3 Yeast Strains & Generations**: Catalog `yeast_strains` (`name`, `supplier`, `attenuation_rate`, `flocculation`) and track serial re-pitching in `yeast_generations` (`yeast_strain_id`, `generation_number`, `harvest_date`) to prevent degraded fermentation performance.

### 4.5 Production Execution & Cellar Logging
- **FR-5.1 Batches**: Initiate production batches (`recipe_id`, `yeast_generation_id`, `brew_date`, `volume_gallons`), serving as the central hub connecting 10 downstream/upstream operational tables.
- **FR-5.2 Brewhouse Logs**: Record brew-day metrics (`batch_id`, `mash_temperature`, `mash_ph`, `boil_time_minutes`, `pre_boil_gravity`).
- **FR-5.3 Fermentation Logs**: Capture time-series fermentation readings (`batch_id`, `vessel_id`, `log_date`, `temperature`, `gravity`, `ph`) from manual entries or automated IoT sensors.
- **FR-5.4 Dry Hopping Logs**: Record hop lot additions during cellar aging (`batch_id`, `lot_id`, `amount`, `addition_date`) for flavor consistency and hop-lot traceability.
- **FR-5.5 Bright Tank Logs**: Track conditioning and carbonation transfers (`batch_id`, `vessel_id`, `transfer_date`, `carbonation_vol`).
- **FR-5.6 Waste Logs**: Log production losses (`batch_id`, `employee_id`, `waste_date`, `volume_lost_gallons`, `reason`).

### 4.6 Quality Assurance & Sensory Analysis
- **FR-6.1 Quality Parameters & Lab Tests**: Define acceptable bounds in `quality_parameters` (`name`, `min_acceptable`, `max_acceptable`) and record `lab_tests` (`batch_id`, `parameter_id`, `tester_id`, `test_date`, `measured_value`, `passed`). The API should validate or auto-evaluate `passed` against parameter thresholds where applicable.
- **FR-6.2 Sensory Panels & Results**: Schedule `sensory_panels` (`batch_id`, `panel_date`, `overall_rating`) and capture individual panelist evaluations in `sensory_results` (`panel_id`, `employee_id`, `score`, `aroma_score`, `flavor_score`, `appearance_score`, `notes`).

### 4.7 Packaging, Sales & Logistics
- **FR-7.1 Packaging Types & Runs**: Define container formats in `packaging_types` (`name`, `volume_ounces`) and record `packaging_runs` (`batch_id`, `packaging_type_id`, `run_date`, `quantity_packaged`).
- **FR-7.2 Packaged Inventory**: Track finished goods by warehouse location (`packaging_run_id`, `warehouse_location`, `quantity_available`). Completing a packaging run must increment or initialize packaged inventory atomically; fulfilling sales orders must decrement `quantity_available` atomically without going negative.
- **FR-7.3 Customers & Sales Orders**: Manage `customers` (`name`, `contact_email`, `shipping_address`, `billing_address`), `sales_orders` (`customer_id`, `order_date`, `total_amount`), and `sales_order_items` (`order_id`, `packaged_inventory_id`, `quantity_ordered`, `unit_price`) with transactional total calculation and stock checks.
- **FR-7.4 Outbound Shipments**: Track delivery via `shipments` (`order_id`, `ship_date`, `tracking_number`, `carrier`).

### 4.8 Traceability & Audit Queries
- **FR-8.1 Glass-to-Soil Trace**: Given a `packaged_inventory.id` or `batch.id`, return the full lineage: packaging run, batch, recipe, beer style, yeast strain/generation, brewhouse log, fermentation logs, dry-hopping lots & suppliers, lab tests, sensory panels, and waste logs.
- **FR-8.2 Batch Spec vs. Actual Audit**: Compare `recipes` targets (`target_og`, `target_fg`, `target_abv`, `target_ibu`) against `brewhouse_logs`, `fermentation_logs`, and `lab_tests`.

---

## 5. Non-Functional Requirements

| Category | Requirement |
| :--- | :--- |
| **Performance** | Index all 37 foreign keys (especially `batch_id` across `fermentation_logs`, `lab_tests`, `packaging_runs`, etc.). Support paginated (`page`, `per_page`), filtered, and sorted collection endpoints. |
| **Data Integrity** | Enforce foreign key constraints, `NOT NULL` constraints, PostgreSQL `CHECK` constraints (e.g., positive quantities/volumes, valid ABV/gravity/pH ranges, non-negative `quantity_available`), and ACID database transactions for inventory & order mutations. |
| **Security** | Argon2 password hashing, HMAC-SHA256 JWT authentication, strict input validation via `validator`, CORS configuration, and optional TLS via `rustls`. |
| **Observability** | Structured request/application logging via `tracing` and `tracing-appender` with daily log rotation; no sensitive secrets or credentials logged. |
| **API Documentation** | Auto-generated OpenAPI 3.x specification (`/api-doc/openapi.json`) and interactive Scalar UI (`/scalar`) kept in sync via Salvo `#[endpoint]` macros. |
| **Scalability** | Multi-brewery scoping via `brewery_id`, connection pooling via SeaORM/SQLx, and stateless HTTP handlers suitable for horizontal scaling. |

---

## 6. Out of Scope (Current Backend Phase)

- Server-rendered HTML views or frontend UI (handled by separate client applications consuming this REST API).
- External ERP/accounting webhooks or automated IoT MQTT broker ingestion (though `fermentation_logs` HTTP endpoints support sensor payloads directly).
- Fine-grained RBAC policy engine beyond authenticated API access (planned as an enhancement over `users` / `employees` roles).
