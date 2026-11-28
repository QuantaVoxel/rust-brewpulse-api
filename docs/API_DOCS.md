# API Documentation (`API_DOCS.md`)

## 1. Overview & Base Information

- **Service**: `brewery-backend` (Salvo + SeaORM + PostgreSQL)
- **Default Local Base URL**: `http://127.0.0.1:8008`
- **OpenAPI Spec**: `GET /api-doc/openapi.json`
- **Interactive Scalar Docs**: `GET /scalar`
- **Content-Type**: `application/json`

---

## 2. Authentication

Protected endpoints require a valid HS256 JWT token via any of the three configured finders (`src/hoops/jwt.rs`):
1. `Authorization: Bearer <token>` header
2. `?token=<token>` query parameter
3. `jwt_token=<token>` HTTP cookie

### Existing Auth & System User Endpoints

| Method | Path | Auth | Description |
| :--- | :--- | :--- | :--- |
| `GET` | `/` | Public | Service liveness banner (`"Hello World from salvo"`) |
| `POST` | `/api/login` | Public | Authenticate user (`username`, `password`) and return JWT + set `jwt_token` cookie |
| `GET` | `/api/users` | JWT | List system users (`?username=`, `?current_page=`, `?page_size=`) |
| `POST` | `/api/users` | JWT | Create a system user (`username` min 5 chars, `password` min 6 chars) |
| `PUT` | `/api/users/{user_id}` | JWT | Update a system user |
| `DELETE` | `/api/users/{user_id}` | JWT | Delete a system user |

#### Example: `POST /api/login`
```json
// Request
{
  "username": "zhangsan",
  "password": "123"
}

// Response (200 OK)
{
  "id": "cdd0e080-5bb1-4442-b6f7-2ba60dbd0555",
  "username": "zhangsan",
  "token": "<jwt>",
  "exp": 1700000000
}
```

---

## 3. `/api/v1` Conventions (Brewery Production Domain)

All 32 Brewery Production Database tables follow consistent REST conventions under `/api/v1` (all protected by JWT):

### Standard CRUD Operations per Resource
| Operation | HTTP Method & Path | Status Codes |
| :--- | :--- | :--- |
| List (paginated) | `GET /api/v1/{resources}` | `200`, `400`, `401` |
| Create | `POST /api/v1/{resources}` | `200`/`201`, `400`, `401`, `409` |
| Read one | `GET /api/v1/{resources}/{id}` | `200`, `401`, `404` |
| Update (partial) | `PATCH /api/v1/{resources}/{id}` | `200`, `400`, `401`, `404`, `409` |
| Delete | `DELETE /api/v1/{resources}/{id}` | `200`, `401`, `404`, `409` |

### Standard Query Parameters
- `page`: Page number (1-indexed, default `1`)
- `per_page`: Page size (default `20`, max `100`)
- `sort`: Sort field, prefix with `-` for descending (e.g., `?sort=-brew_date`)
- Foreign-key & domain filters per resource (listed below).

### Standard Paginated Response Envelope
```json
{
  "data": [],
  "total": 0,
  "page": 1,
  "per_page": 20,
  "total_pages": 0
}
```

### Standard Error Response (`StatusError`)
```json
{
  "error": {
    "code": 400,
    "name": "Bad Request",
    "brief": "Validation failed or invalid input",
    "detail": "..."
  }
}
```

---

## 4. Domain Endpoint Reference (All 32 Tables)

### 4.1 Core Operations & Staffing

#### `breweries` — `/api/v1/breweries`
- **Fields**: `id`, `name` (str), `address` (str), `city` (str), `state` (str)
- **Filters**: `?city=`, `?state=`
- **Nested**:
  - `GET /api/v1/breweries/{breweryId}/departments`
  - `GET /api/v1/breweries/{breweryId}/equipment`

#### `departments` — `/api/v1/departments`
- **Fields**: `id`, `brewery_id` (int, FK), `name` (str)
- **Filters**: `?brewery_id=`
- **Nested**:
  - `GET /api/v1/departments/{departmentId}/employees`

#### `employees` — `/api/v1/employees`
- **Fields**: `id`, `department_id` (int, FK), `first_name` (str), `last_name` (str), `role` (str)
- **Filters**: `?department_id=`, `?role=`
- **Nested**:
  - `GET /api/v1/employees/{employeeId}/lab-tests` (via `tester_id`)
  - `GET /api/v1/employees/{employeeId}/maintenance-logs` (via `employee_id`)
  - `GET /api/v1/employees/{employeeId}/sensory-results` (via `employee_id`)
  - `GET /api/v1/employees/{employeeId}/waste-logs` (via `employee_id`)

---

### 4.2 Asset Management

#### `equipment_types` — `/api/v1/equipment-types`
- **Fields**: `id`, `name` (str), `description` (text)
- **Nested**:
  - `GET /api/v1/equipment-types/{typeId}/equipment`

#### `equipment` — `/api/v1/equipment`
- **Fields**: `id`, `brewery_id` (int, FK), `type_id` (int, FK), `name` (str), `capacity_gallons` (decimal 10,2)
- **Filters**: `?brewery_id=`, `?type_id=`
- **Nested**:
  - `GET /api/v1/equipment/{equipmentId}/bright-tank-logs` (via `vessel_id`)
  - `GET /api/v1/equipment/{equipmentId}/fermentation-logs` (via `vessel_id`)
  - `GET /api/v1/equipment/{equipmentId}/maintenance-logs` (via `equipment_id`)

#### `maintenance_logs` — `/api/v1/maintenance-logs`
- **Fields**: `id`, `equipment_id` (int, FK), `employee_id` (int, FK), `maintenance_date` (date), `description` (text), `cost` (decimal 10,2)
- **Filters**: `?equipment_id=`, `?employee_id=`

---

### 4.3 Inventory Management & Suppliers

#### `ingredient_categories` — `/api/v1/ingredient-categories`
- **Fields**: `id`, `name` (str), `description` (text)
- **Nested**:
  - `GET /api/v1/ingredient-categories/{categoryId}/ingredients`

#### `ingredients` — `/api/v1/ingredients`
- **Fields**: `id`, `category_id` (int, FK), `name` (str), `unit_of_measure` (str)
- **Filters**: `?category_id=`
- **Nested**:
  - `GET /api/v1/ingredients/{ingredientId}/inventory-lots`
  - `GET /api/v1/ingredients/{ingredientId}/recipe-ingredients`

#### `suppliers` — `/api/v1/suppliers`
- **Fields**: `id`, `name` (str), `contact_name` (str), `email` (str), `phone` (str)
- **Nested**:
  - `GET /api/v1/suppliers/{supplierId}/inventory-lots`

#### `inventory_lots` — `/api/v1/inventory-lots`
- **Fields**: `id`, `ingredient_id` (int, FK), `supplier_id` (int, FK), `lot_number` (str), `quantity_received` (decimal 12,2), `received_date` (date), `expiration_date` (date)
- **Filters**: `?ingredient_id=`, `?supplier_id=`
- **Special / Nested**:
  - `GET /api/v1/inventory-lots/expiring?before=YYYY-MM-DD` — Upcoming expiration audit
  - `GET /api/v1/inventory-lots/{inventoryLotId}/dry-hopping-logs` (via `lot_id`)

---

### 4.4 Recipe Formulation & Yeast Lifecycle

#### `beer_styles` — `/api/v1/beer-styles`
- **Fields**: `id`, `name` (str), `description` (text), `category` (str)
- **Filters**: `?category=`
- **Nested**:
  - `GET /api/v1/beer-styles/{styleId}/recipes`

#### `recipes` — `/api/v1/recipes`
- **Fields**: `id`, `style_id` (int, FK), `name` (str), `target_og` (decimal 4,3), `target_fg` (decimal 4,3), `target_abv` (decimal 4,2), `target_ibu` (int)
- **Filters**: `?style_id=`
- **Nested**:
  - `GET /api/v1/recipes/{recipeId}/batches`
  - `GET /api/v1/recipes/{recipeId}/recipe-ingredients`

#### `recipe_ingredients` — `/api/v1/recipe-ingredients`
- **Fields**: `id`, `recipe_id` (int, FK), `ingredient_id` (int, FK), `amount` (decimal 10,2), `addition_time_minutes` (int)
- **Filters**: `?recipe_id=`, `?ingredient_id=`

#### `yeast_strains` — `/api/v1/yeast-strains`
- **Fields**: `id`, `name` (str), `supplier` (str), `attenuation_rate` (decimal 4,2), `flocculation` (str)
- **Nested**:
  - `GET /api/v1/yeast-strains/{strainId}/yeast-generations`

#### `yeast_generations` — `/api/v1/yeast-generations`
- **Fields**: `id`, `yeast_strain_id` (int, FK), `generation_number` (int), `harvest_date` (date)
- **Filters**: `?yeast_strain_id=`
- **Nested**:
  - `GET /api/v1/yeast-generations/{generationId}/batches`

---

### 4.5 Production Execution & Cellar Logs

#### `batches` — `/api/v1/batches`
- **Fields**: `id`, `recipe_id` (int, FK), `yeast_generation_id` (int, FK), `brew_date` (date), `volume_gallons` (decimal 10,2)
- **Filters**: `?recipe_id=`, `?yeast_generation_id=`
- **Nested**:
  - `GET /api/v1/batches/{batchId}/brewhouse-logs`
  - `GET /api/v1/batches/{batchId}/fermentation-logs`
  - `GET /api/v1/batches/{batchId}/dry-hopping-logs`
  - `GET /api/v1/batches/{batchId}/bright-tank-logs`
  - `GET /api/v1/batches/{batchId}/waste-logs`
  - `GET /api/v1/batches/{batchId}/lab-tests`
  - `GET /api/v1/batches/{batchId}/sensory-panels`
  - `GET /api/v1/batches/{batchId}/packaging-runs`
- **Special**:
  - `GET /api/v1/batches/{batchId}/trace` — Full lineage & QA/ingredient trace
  - `GET /api/v1/batches/{batchId}/audit` — Target recipe specs vs. actual readings & losses

#### `brewhouse_logs` — `/api/v1/brewhouse-logs`
- **Fields**: `id`, `batch_id` (int, FK), `mash_temperature` (decimal 5,2), `mash_ph` (decimal 3,2), `boil_time_minutes` (int), `pre_boil_gravity` (decimal 4,3)
- **Filters**: `?batch_id=`

#### `fermentation_logs` — `/api/v1/fermentation-logs`
- **Fields**: `id`, `batch_id` (int, FK), `vessel_id` (int, FK), `log_date` (timestamp), `temperature` (decimal 5,2), `gravity` (decimal 4,3), `ph` (decimal 3,2)
- **Filters**: `?batch_id=`, `?vessel_id=`

#### `dry_hopping_logs` — `/api/v1/dry-hopping-logs`
- **Fields**: `id`, `batch_id` (int, FK), `lot_id` (int, FK), `amount` (decimal 10,2), `addition_date` (date)
- **Filters**: `?batch_id=`, `?lot_id=`

#### `bright_tank_logs` — `/api/v1/bright-tank-logs`
- **Fields**: `id`, `batch_id` (int, FK), `vessel_id` (int, FK), `transfer_date` (date), `carbonation_vol` (decimal 3,2)
- **Filters**: `?batch_id=`, `?vessel_id=`

#### `waste_logs` — `/api/v1/waste-logs`
- **Fields**: `id`, `batch_id` (int, FK), `employee_id` (int, FK), `waste_date` (date), `volume_lost_gallons` (decimal 10,2), `reason` (text)
- **Filters**: `?batch_id=`, `?employee_id=`

---

### 4.6 Quality Assurance & Sensory Evaluation

#### `quality_parameters` — `/api/v1/quality-parameters`
- **Fields**: `id`, `name` (str), `min_acceptable` (decimal 10,4), `max_acceptable` (decimal 10,4)
- **Nested**:
  - `GET /api/v1/quality-parameters/{parameterId}/lab-tests`

#### `lab_tests` — `/api/v1/lab-tests`
- **Fields**: `id`, `batch_id` (int, FK), `parameter_id` (int, FK), `tester_id` (int, FK), `test_date` (timestamp), `measured_value` (decimal 10,4), `passed` (bool)
- **Filters**: `?batch_id=`, `?parameter_id=`, `?tester_id=`, `?passed=`

#### `sensory_panels` — `/api/v1/sensory-panels`
- **Fields**: `id`, `batch_id` (int, FK), `panel_date` (date), `overall_rating` (decimal 3,1)
- **Filters**: `?batch_id=`
- **Nested**:
  - `GET /api/v1/sensory-panels/{panelId}/sensory-results`

#### `sensory_results` — `/api/v1/sensory-results`
- **Fields**: `id`, `panel_id` (int, FK), `employee_id` (int, FK), `score` (int), `aroma_score` (int), `flavor_score` (int), `appearance_score` (int), `notes` (text)
- **Filters**: `?panel_id=`, `?employee_id=`

---

### 4.7 Packaging, Sales & Logistics

#### `packaging_types` — `/api/v1/packaging-types`
- **Fields**: `id`, `name` (str), `volume_ounces` (decimal 6,2)
- **Nested**:
  - `GET /api/v1/packaging-types/{typeId}/packaging-runs`

#### `packaging_runs` — `/api/v1/packaging-runs`
- **Fields**: `id`, `batch_id` (int, FK), `packaging_type_id` (int, FK), `run_date` (date), `quantity_packaged` (int)
- **Filters**: `?batch_id=`, `?packaging_type_id=`
- **Nested**:
  - `GET /api/v1/packaging-runs/{packagingRunId}/packaged-inventories`

#### `packaged_inventory` — `/api/v1/packaged-inventory`
- **Fields**: `id`, `packaging_run_id` (int, FK), `warehouse_location` (str), `quantity_available` (int)
- **Filters**: `?packaging_run_id=`, `?warehouse_location=`
- **Special / Nested**:
  - `GET /api/v1/packaged-inventory/{packagedInventoryId}/sales-order-items`
  - `GET /api/v1/packaged-inventory/{packagedInventoryId}/trace` — Glass-to-soil trace from finished goods

#### `customers` — `/api/v1/customers`
- **Fields**: `id`, `name` (str), `contact_email` (str), `shipping_address` (str), `billing_address` (str)
- **Nested**:
  - `GET /api/v1/customers/{customerId}/sales-orders`

#### `sales_orders` — `/api/v1/sales-orders`
- **Fields**: `id`, `customer_id` (int, FK), `order_date` (date), `total_amount` (decimal 10,2)
- **Filters**: `?customer_id=`
- **Nested**:
  - `GET /api/v1/sales-orders/{orderId}/items`
  - `GET /api/v1/sales-orders/{orderId}/shipments`

#### `sales_order_items` — `/api/v1/sales-order-items`
- **Fields**: `id`, `order_id` (int, FK), `packaged_inventory_id` (int, FK), `quantity_ordered` (int), `unit_price` (decimal 10,2)
- **Filters**: `?order_id=`, `?packaged_inventory_id=`

#### `shipments` — `/api/v1/shipments`
- **Fields**: `id`, `order_id` (int, FK), `ship_date` (date), `tracking_number` (str), `carrier` (str)
- **Filters**: `?order_id=`, `?carrier=`
