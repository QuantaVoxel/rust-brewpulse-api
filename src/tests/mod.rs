use std::sync::Once;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use salvo::http::StatusCode;
use salvo::test::{ResponseExt, TestClient};
use serde_json::{json, Value};
use std::str::FromStr;
use validator::Validate;

use crate::dtos::auth::UserRole;
use crate::dtos::v1::inventory::suppliers::CreateSupplierRequest;
use crate::dtos::v1::formulation::recipes::CreateRecipeRequest;
use crate::dtos::v1::formulation::yeast_strains::CreateYeastStrainRequest;
use crate::dtos::v1::packaging::packaging_runs::CreatePackagingRunRequest;
use crate::dtos::v1::packaging::packaging_types::CreatePackagingTypeRequest;
use crate::dtos::v1::production::batches::CreateBatchRequest;
use crate::dtos::v1::production::brewhouse_logs::CreateBrewhouseLogRequest;
use crate::dtos::v1::production::fermentation_logs::{
    BulkCreateFermentationLogsRequest, CreateFermentationLogRequest,
};
use crate::dtos::v1::quality::quality_parameters::CreateQualityParameterRequest;
use crate::dtos::v1::quality::sensory_panels::CreateSensoryPanelRequest;
use crate::dtos::v1::quality::sensory_results::CreateSensoryResultRequest;
use crate::dtos::v1::sales::customers::CreateCustomerRequest;
use crate::dtos::v1::sales::sales_orders::{CreateSalesOrderItemInput, CreateSalesOrderRequest};
use crate::dtos::v1::sales::shipments::CreateShipmentRequest;
use crate::{config, db, hoops::jwt, routers};

static INIT_CONFIG: Once = Once::new();

pub fn init_test_config() {
    INIT_CONFIG.call_once(config::init);
}

#[tokio::test]
async fn test_hello_world() {
    init_test_config();
    let service = routers::service();
    let content = TestClient::get(format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    ))
    .send(&service)
    .await
    .take_string()
    .await
    .unwrap();
    assert_eq!(content, "Hello World from salvo");
}

#[tokio::test]
async fn test_openapi_spec_and_auth_guard_phase2_and_phase3() {
    init_test_config();
    let service = routers::service();
    let base = format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    );

    let mut unauth_res = TestClient::get(format!("{base}/api/v1/inventory-lots"))
        .send(&service)
        .await;
    assert_eq!(unauth_res.status_code, Some(StatusCode::UNAUTHORIZED));
    let unauth_json: Value = unauth_res.take_json().await.unwrap();
    assert_eq!(unauth_json["error"]["code"], 401);

    let mut not_found_route = TestClient::get(format!("{base}/api/v1/does-not-exist"))
        .send(&service)
        .await;
    assert_eq!(not_found_route.status_code, Some(StatusCode::NOT_FOUND));
    let nf_json: Value = not_found_route.take_json().await.unwrap();
    assert_eq!(nf_json["error"]["code"], 404);

    let mut oapi_res = TestClient::get(format!("{base}/api-doc/openapi.json"))
        .send(&service)
        .await;
    assert_eq!(oapi_res.status_code, Some(StatusCode::OK));
    let spec = oapi_res.take_string().await.unwrap();

    for expected_path in [
        "/health",
        "/api/login",
        "/api/users",
        // Phase 2
        "/api/v1/breweries",
        "/api/v1/breweries/{id}",
        "/api/v1/breweries/{id}/departments",
        "/api/v1/breweries/{id}/equipment",
        "/api/v1/departments",
        "/api/v1/departments/{id}/employees",
        "/api/v1/employees",
        "/api/v1/employees/{id}/maintenance-logs",
        "/api/v1/employees/{id}/lab-tests",
        "/api/v1/employees/{id}/sensory-results",
        "/api/v1/employees/{id}/waste-logs",
        "/api/v1/equipment-types",
        "/api/v1/equipment-types/{id}/equipment",
        "/api/v1/equipment",
        "/api/v1/equipment/{id}/fermentation-logs",
        "/api/v1/equipment/{id}/bright-tank-logs",
        "/api/v1/equipment/{id}/maintenance-logs",
        "/api/v1/maintenance-logs",
        // Phase 3
        "/api/v1/ingredient-categories",
        "/api/v1/ingredient-categories/{id}",
        "/api/v1/ingredient-categories/{id}/ingredients",
        "/api/v1/ingredients",
        "/api/v1/ingredients/{id}",
        "/api/v1/ingredients/{id}/inventory-lots",
        "/api/v1/ingredients/{id}/recipe-ingredients",
        "/api/v1/suppliers",
        "/api/v1/suppliers/{id}",
        "/api/v1/suppliers/{id}/inventory-lots",
        "/api/v1/inventory-lots",
        "/api/v1/inventory-lots/expiring",
        "/api/v1/inventory-lots/{id}",
        "/api/v1/inventory-lots/{id}/dry-hopping-logs",
        "/api/v1/beer-styles",
        "/api/v1/beer-styles/{id}",
        "/api/v1/beer-styles/{id}/recipes",
        "/api/v1/recipes",
        "/api/v1/recipes/{id}",
        "/api/v1/recipes/{id}/batches",
        "/api/v1/recipes/{id}/recipe-ingredients",
        "/api/v1/recipe-ingredients",
        "/api/v1/recipe-ingredients/{id}",
        "/api/v1/yeast-strains",
        "/api/v1/yeast-strains/{id}",
        "/api/v1/yeast-strains/{id}/yeast-generations",
        "/api/v1/yeast-generations",
        "/api/v1/yeast-generations/{id}",
        "/api/v1/yeast-generations/{id}/batches",
    ] {
        assert!(
            spec.contains(&format!("\"{expected_path}\"")),
            "OpenAPI spec missing path: {expected_path}"
        );
    }

    for expected_schema in [
        "BreweryResponse",
        "IngredientCategoryResponse",
        "IngredientResponse",
        "SupplierResponse",
        "InventoryLotResponse",
        "BeerStyleResponse",
        "RecipeResponse",
        "RecipeIngredientResponse",
        "YeastStrainResponse",
        "YeastGenerationResponse",
        "bearer_auth",
    ] {
        assert!(
            spec.contains(expected_schema),
            "OpenAPI spec missing schema/security: {expected_schema}"
        );
    }
}

#[test]
fn test_phase3_dto_domain_validations() {
    let bad_supplier = CreateSupplierRequest {
        name: "Yakima Chief".into(),
        contact_name: "Hop Desk".into(),
        email: "not-an-email".into(),
        phone: "555-0100".into(),
    };
    assert!(bad_supplier.validate().is_err());

    let bad_recipe = CreateRecipeRequest {
        style_id: 1,
        name: "Imperial IPA".into(),
        target_og: Decimal::from_str("12.500").unwrap(), // exceeds DECIMAL(4,3)
        target_fg: Decimal::from_str("1.012").unwrap(),
        target_abv: Decimal::from_str("8.50").unwrap(),
        target_ibu: 75,
    };
    assert!(bad_recipe.validate().is_err());

    let bad_yeast = CreateYeastStrainRequest {
        name: "US-05".into(),
        supplier: "Fermentis".into(),
        attenuation_rate: Decimal::from_str("100.00").unwrap(), // exceeds DECIMAL(4,2)
        flocculation: "Medium".into(),
    };
    assert!(bad_yeast.validate().is_err());

    let valid_yeast = CreateYeastStrainRequest {
        name: "US-05".into(),
        supplier: "Fermentis".into(),
        attenuation_rate: Decimal::from_str("81.50").unwrap(),
        flocculation: "Medium".into(),
    };
    assert!(valid_yeast.validate().is_ok());

    let _ = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
}

#[tokio::test]
#[ignore = "requires running PostgreSQL instance"]
async fn test_phase2_and_phase3_crud_and_domain_workflows() {
    init_test_config();
    db::init(&config::get().db).await;

    let service = routers::service();
    let base = format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    );
    let (token, _) = jwt::get_token("test-user-id", UserRole::Admin).unwrap();
    let auth_header = format!("Bearer {token}");

    // 1. Ingredient Category -> Ingredient -> Supplier -> FIFO Inventory Lots
    let mut cat_res = TestClient::post(format!("{base}/api/v1/ingredient-categories"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "name": "Hops",
            "description": "Pellet and whole-cone hops"
        }))
        .send(&service)
        .await;
    assert_eq!(cat_res.status_code, Some(StatusCode::CREATED));
    let cat_id = cat_res.take_json::<Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();

    let mut ing_res = TestClient::post(format!("{base}/api/v1/ingredients"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "category_id": cat_id,
            "name": "Citra T90",
            "unit_of_measure": "lbs"
        }))
        .send(&service)
        .await;
    assert_eq!(ing_res.status_code, Some(StatusCode::CREATED));
    let ing_id = ing_res.take_json::<Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();

    let mut sup_res = TestClient::post(format!("{base}/api/v1/suppliers"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "name": "Yakima Hops Co",
            "contact_name": "Jane Grower",
            "email": "jane@yakimahops.example.com",
            "phone": "+1-509-555-0199"
        }))
        .send(&service)
        .await;
    assert_eq!(sup_res.status_code, Some(StatusCode::CREATED));
    let sup_id = sup_res.take_json::<Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();

    // Invalid lot dates (expiration < received) -> 400
    let bad_lot = TestClient::post(format!("{base}/api/v1/inventory-lots"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "ingredient_id": ing_id,
            "supplier_id": sup_id,
            "lot_number": "BAD-LOT",
            "quantity_received": "44.00",
            "received_date": "2026-11-20",
            "expiration_date": "2026-11-01"
        }))
        .send(&service)
        .await;
    assert_eq!(bad_lot.status_code, Some(StatusCode::BAD_REQUEST));

    let mut lot_late = TestClient::post(format!("{base}/api/v1/inventory-lots"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "ingredient_id": ing_id,
            "supplier_id": sup_id,
            "lot_number": "LOT-2026-B",
            "quantity_received": "44.00",
            "received_date": "2026-10-15",
            "expiration_date": "2027-10-15"
        }))
        .send(&service)
        .await;
    assert_eq!(lot_late.status_code, Some(StatusCode::CREATED));
    let lot_late_id = lot_late.take_json::<Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();

    let mut lot_early = TestClient::post(format!("{base}/api/v1/inventory-lots"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "ingredient_id": ing_id,
            "supplier_id": sup_id,
            "lot_number": "LOT-2026-A",
            "quantity_received": "22.00",
            "received_date": "2026-09-01",
            "expiration_date": "2027-03-01"
        }))
        .send(&service)
        .await;
    assert_eq!(lot_early.status_code, Some(StatusCode::CREATED));
    let lot_early_id = lot_early.take_json::<Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();

    // Verify FIFO ordering returns LOT-2026-A before LOT-2026-B
    let mut fifo_res = TestClient::get(format!(
        "{base}/api/v1/inventory-lots?ingredient_id={ing_id}"
    ))
    .add_header("authorization", &auth_header, true)
    .send(&service)
    .await;
    assert_eq!(fifo_res.status_code, Some(StatusCode::OK));
    let fifo_json: Value = fifo_res.take_json().await.unwrap();
    assert_eq!(fifo_json["data"][0]["id"], lot_early_id);
    assert_eq!(fifo_json["data"][1]["id"], lot_late_id);

    // 2. Beer Style -> Recipe -> Recipe Ingredient & Yeast Strain -> Yeast Generation
    let mut style_res = TestClient::post(format!("{base}/api/v1/beer-styles"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "name": "American IPA",
            "description": "Hop-forward pale ale",
            "category": "IPA"
        }))
        .send(&service)
        .await;
    assert_eq!(style_res.status_code, Some(StatusCode::CREATED));
    let style_id = style_res.take_json::<Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();

    let mut recipe_res = TestClient::post(format!("{base}/api/v1/recipes"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "style_id": style_id,
            "name": "West Coast Citra IPA",
            "target_og": "1.064",
            "target_fg": "1.011",
            "target_abv": "6.90",
            "target_ibu": 65
        }))
        .send(&service)
        .await;
    assert_eq!(recipe_res.status_code, Some(StatusCode::CREATED));
    let recipe_id = recipe_res.take_json::<Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();

    let mut bom_res = TestClient::post(format!("{base}/api/v1/recipe-ingredients"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "recipe_id": recipe_id,
            "ingredient_id": ing_id,
            "amount": "11.50",
            "addition_time_minutes": 15
        }))
        .send(&service)
        .await;
    assert_eq!(bom_res.status_code, Some(StatusCode::CREATED));
    let bom_id = bom_res.take_json::<Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();

    let mut strain_res = TestClient::post(format!("{base}/api/v1/yeast-strains"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "name": "Chico Ale",
            "supplier": "White Labs",
            "attenuation_rate": "78.50",
            "flocculation": "Medium"
        }))
        .send(&service)
        .await;
    assert_eq!(strain_res.status_code, Some(StatusCode::CREATED));
    let strain_id = strain_res.take_json::<Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();

    let mut gen_res = TestClient::post(format!("{base}/api/v1/yeast-generations"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "yeast_strain_id": strain_id,
            "generation_number": 1,
            "harvest_date": "2026-11-25"
        }))
        .send(&service)
        .await;
    assert_eq!(gen_res.status_code, Some(StatusCode::CREATED));
    let gen_id = gen_res.take_json::<Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();

    // Cleanup in FK-safe reverse order
    for del_url in [
        format!("{base}/api/v1/yeast-generations/{gen_id}"),
        format!("{base}/api/v1/yeast-strains/{strain_id}"),
        format!("{base}/api/v1/recipe-ingredients/{bom_id}"),
        format!("{base}/api/v1/recipes/{recipe_id}"),
        format!("{base}/api/v1/beer-styles/{style_id}"),
        format!("{base}/api/v1/inventory-lots/{lot_early_id}"),
        format!("{base}/api/v1/inventory-lots/{lot_late_id}"),
        format!("{base}/api/v1/suppliers/{sup_id}"),
        format!("{base}/api/v1/ingredients/{ing_id}"),
        format!("{base}/api/v1/ingredient-categories/{cat_id}"),
    ] {
        let r = TestClient::delete(del_url)
            .add_header("authorization", &auth_header, true)
            .send(&service)
            .await;
        assert_eq!(r.status_code, Some(StatusCode::OK));
    }
}

#[tokio::test]
async fn test_openapi_spec_and_auth_guard_phase4() {
    init_test_config();
    let service = routers::service();
    let base = format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    );

    let unauth_res = TestClient::get(format!("{base}/api/v1/batches"))
        .send(&service)
        .await;
    assert_eq!(unauth_res.status_code, Some(StatusCode::UNAUTHORIZED));

    let unauth_bulk = TestClient::post(format!("{base}/api/v1/fermentation-logs/bulk"))
        .json(&json!({ "logs": [] }))
        .send(&service)
        .await;
    assert_eq!(unauth_bulk.status_code, Some(StatusCode::UNAUTHORIZED));

    let mut oapi_res = TestClient::get(format!("{base}/api-doc/openapi.json"))
        .send(&service)
        .await;
    assert_eq!(oapi_res.status_code, Some(StatusCode::OK));
    let spec = oapi_res.take_string().await.unwrap();

    for expected_path in [
        "/api/v1/batches",
        "/api/v1/batches/{id}",
        "/api/v1/batches/{id}/brewhouse-logs",
        "/api/v1/batches/{id}/fermentation-logs",
        "/api/v1/batches/{id}/dry-hopping-logs",
        "/api/v1/batches/{id}/bright-tank-logs",
        "/api/v1/batches/{id}/waste-logs",
        "/api/v1/batches/{id}/lab-tests",
        "/api/v1/batches/{id}/sensory-panels",
        "/api/v1/batches/{id}/packaging-runs",
        "/api/v1/brewhouse-logs",
        "/api/v1/brewhouse-logs/{id}",
        "/api/v1/fermentation-logs",
        "/api/v1/fermentation-logs/bulk",
        "/api/v1/fermentation-logs/{id}",
        "/api/v1/dry-hopping-logs",
        "/api/v1/dry-hopping-logs/{id}",
        "/api/v1/bright-tank-logs",
        "/api/v1/bright-tank-logs/{id}",
        "/api/v1/waste-logs",
        "/api/v1/waste-logs/{id}",
    ] {
        assert!(
            spec.contains(&format!("\"{expected_path}\"")),
            "OpenAPI spec missing Phase 4 path: {expected_path}"
        );
    }

    for expected_schema in [
        "BatchResponse",
        "BrewhouseLogResponse",
        "FermentationLogResponse",
        "BulkCreateFermentationLogsRequest",
        "BulkCreateFermentationLogsResponse",
        "DryHoppingLogResponse",
        "BrightTankLogResponse",
        "WasteLogResponse",
        "SensoryPanelResponse",
        "PackagingRunResponse",
    ] {
        assert!(
            spec.contains(expected_schema),
            "OpenAPI spec missing Phase 4 schema: {expected_schema}"
        );
    }
}

#[test]
fn test_phase4_dto_domain_validations() {
    let bad_batch = CreateBatchRequest {
        recipe_id: 1,
        yeast_generation_id: 1,
        brew_date: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
        volume_gallons: Decimal::ZERO,
    };
    assert!(bad_batch.validate().is_err());

    let bad_brewhouse = CreateBrewhouseLogRequest {
        batch_id: 1,
        mash_temperature: Decimal::from_str("152.50").unwrap(),
        mash_ph: Decimal::from_str("10.50").unwrap(), // exceeds DECIMAL(3,2)
        boil_time_minutes: 60,
        pre_boil_gravity: Decimal::from_str("1.052").unwrap(),
    };
    assert!(bad_brewhouse.validate().is_err());

    let dt = NaiveDate::from_ymd_opt(2026, 11, 30)
        .unwrap()
        .and_hms_opt(14, 0, 0)
        .unwrap();

    let empty_bulk = BulkCreateFermentationLogsRequest { logs: vec![] };
    assert!(empty_bulk.validate().is_err());

    let invalid_nested_bulk = BulkCreateFermentationLogsRequest {
        logs: vec![CreateFermentationLogRequest {
            batch_id: 1,
            vessel_id: 1,
            log_date: dt,
            temperature: Decimal::from_str("68.00").unwrap(),
            gravity: Decimal::ZERO, // invalid gravity
            ph: Decimal::from_str("4.20").unwrap(),
        }],
    };
    assert!(invalid_nested_bulk.validate().is_err());

    let valid_bulk = BulkCreateFermentationLogsRequest {
        logs: vec![CreateFermentationLogRequest {
            batch_id: 1,
            vessel_id: 1,
            log_date: dt,
            temperature: Decimal::from_str("68.00").unwrap(),
            gravity: Decimal::from_str("1.045").unwrap(),
            ph: Decimal::from_str("4.20").unwrap(),
        }],
    };
    assert!(valid_bulk.validate().is_ok());
}

#[tokio::test]
#[ignore = "requires running PostgreSQL instance"]
async fn test_phase4_production_and_bulk_fermentation() {
    init_test_config();
    db::init(&config::get().db).await;

    let service = routers::service();
    let base = format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    );
    let (token, _) = jwt::get_token("test-user-id", UserRole::Admin).unwrap();
    let auth_header = format!("Bearer {token}");

    // Verify bulk fermentation endpoint rejects empty array with 400
    let empty_bulk_res = TestClient::post(format!("{base}/api/v1/fermentation-logs/bulk"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({ "logs": [] }))
        .send(&service)
        .await;
    assert_eq!(empty_bulk_res.status_code, Some(StatusCode::BAD_REQUEST));

    // Verify bulk fermentation endpoint rolls back atomically on FK violation (409)
    let fk_fail_bulk = TestClient::post(format!("{base}/api/v1/fermentation-logs/bulk"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "logs": [{
                "batch_id": 9999999,
                "vessel_id": 9999999,
                "log_date": "2026-11-30T12:00:00",
                "temperature": "68.50",
                "gravity": "1.050",
                "ph": "4.30"
            }]
        }))
        .send(&service)
        .await;
    assert_eq!(fk_fail_bulk.status_code, Some(StatusCode::CONFLICT));
}

#[tokio::test]
async fn test_openapi_spec_and_auth_guard_phase5() {
    init_test_config();
    let service = routers::service();
    let base = format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    );

    for path in [
        "/api/v1/quality-parameters",
        "/api/v1/lab-tests",
        "/api/v1/sensory-panels",
        "/api/v1/sensory-results",
    ] {
        let unauth_res = TestClient::get(format!("{base}{path}")).send(&service).await;
        assert_eq!(unauth_res.status_code, Some(StatusCode::UNAUTHORIZED));
    }

    let mut oapi_res = TestClient::get(format!("{base}/api-doc/openapi.json"))
        .send(&service)
        .await;
    assert_eq!(oapi_res.status_code, Some(StatusCode::OK));
    let spec = oapi_res.take_string().await.unwrap();

    for expected_path in [
        "/api/v1/quality-parameters",
        "/api/v1/quality-parameters/{id}",
        "/api/v1/quality-parameters/{id}/lab-tests",
        "/api/v1/lab-tests",
        "/api/v1/lab-tests/{id}",
        "/api/v1/sensory-panels",
        "/api/v1/sensory-panels/{id}",
        "/api/v1/sensory-panels/{id}/sensory-results",
        "/api/v1/sensory-results",
        "/api/v1/sensory-results/{id}",
    ] {
        assert!(
            spec.contains(&format!("\"{expected_path}\"")),
            "OpenAPI spec missing Phase 5 path: {expected_path}"
        );
    }

    for expected_schema in [
        "QualityParameterResponse",
        "CreateQualityParameterRequest",
        "LabTestResponse",
        "CreateLabTestRequest",
        "SensoryPanelResponse",
        "CreateSensoryPanelRequest",
        "SensoryResultResponse",
        "CreateSensoryResultRequest",
    ] {
        assert!(
            spec.contains(expected_schema),
            "OpenAPI spec missing Phase 5 schema: {expected_schema}"
        );
    }
}

#[test]
fn test_phase5_dto_domain_validations() {
    let bad_param = CreateQualityParameterRequest {
        name: "   ".into(),
        min_acceptable: Decimal::from_str("4.0000").unwrap(),
        max_acceptable: Decimal::from_str("4.6000").unwrap(),
    };
    assert!(bad_param.validate().is_err());

    let bad_panel = CreateSensoryPanelRequest {
        batch_id: 1,
        panel_date: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
        overall_rating: Some(Decimal::from_str("100.0").unwrap()),
    };
    assert!(bad_panel.validate().is_err());

    let valid_panel = CreateSensoryPanelRequest {
        batch_id: 1,
        panel_date: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
        overall_rating: None,
    };
    assert!(valid_panel.validate().is_ok());

    let bad_result_score = CreateSensoryResultRequest {
        panel_id: 1,
        employee_id: 1,
        score: 101,
        aroma_score: 80,
        flavor_score: 80,
        appearance_score: 80,
        notes: "Clean finish".into(),
    };
    assert!(bad_result_score.validate().is_err());

    let bad_result_notes = CreateSensoryResultRequest {
        panel_id: 1,
        employee_id: 1,
        score: 85,
        aroma_score: 80,
        flavor_score: 85,
        appearance_score: 90,
        notes: "   ".into(),
    };
    assert!(bad_result_notes.validate().is_err());

    let valid_result = CreateSensoryResultRequest {
        panel_id: 1,
        employee_id: 1,
        score: 85,
        aroma_score: 80,
        flavor_score: 85,
        appearance_score: 90,
        notes: "Crisp citrus aroma".into(),
    };
    assert!(valid_result.validate().is_ok());
}

#[tokio::test]
#[ignore = "requires running PostgreSQL instance"]
async fn test_phase5_qa_and_sensory_workflows() {
    init_test_config();
    db::init(&config::get().db).await;

    let service = routers::service();
    let base = format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    );
    let (token, _) = jwt::get_token("test-user-id", UserRole::Admin).unwrap();
    let auth_header = format!("Bearer {token}");

    // Invalid quality parameter bounds (min > max) -> 400
    let bad_param = TestClient::post(format!("{base}/api/v1/quality-parameters"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "name": "Invalid pH",
            "min_acceptable": "5.0000",
            "max_acceptable": "4.0000"
        }))
        .send(&service)
        .await;
    assert_eq!(bad_param.status_code, Some(StatusCode::BAD_REQUEST));

    let mut param_res = TestClient::post(format!("{base}/api/v1/quality-parameters"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "name": "Finished Beer pH",
            "min_acceptable": "4.1000",
            "max_acceptable": "4.5000"
        }))
        .send(&service)
        .await;
    assert_eq!(param_res.status_code, Some(StatusCode::CREATED));
    let param_id = param_res.take_json::<Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();

    // Cleanup
    let del = TestClient::delete(format!("{base}/api/v1/quality-parameters/{param_id}"))
        .add_header("authorization", &auth_header, true)
        .send(&service)
        .await;
    assert_eq!(del.status_code, Some(StatusCode::OK));
}

#[tokio::test]
async fn test_openapi_spec_and_auth_guard_phase6() {
    init_test_config();
    let service = routers::service();
    let base = format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    );

    for path in [
        "/api/v1/packaging-types",
        "/api/v1/packaging-runs",
        "/api/v1/packaged-inventory",
        "/api/v1/customers",
        "/api/v1/sales-orders",
        "/api/v1/sales-order-items",
        "/api/v1/shipments",
    ] {
        let unauth_res = TestClient::get(format!("{base}{path}")).send(&service).await;
        assert_eq!(unauth_res.status_code, Some(StatusCode::UNAUTHORIZED));
    }

    let mut oapi_res = TestClient::get(format!("{base}/api-doc/openapi.json"))
        .send(&service)
        .await;
    assert_eq!(oapi_res.status_code, Some(StatusCode::OK));
    let spec = oapi_res.take_string().await.unwrap();

    for expected_path in [
        "/api/v1/packaging-types",
        "/api/v1/packaging-types/{id}",
        "/api/v1/packaging-types/{id}/packaging-runs",
        "/api/v1/packaging-runs",
        "/api/v1/packaging-runs/{id}",
        "/api/v1/packaging-runs/{id}/packaged-inventories",
        "/api/v1/packaged-inventory",
        "/api/v1/packaged-inventory/{id}",
        "/api/v1/packaged-inventory/{id}/sales-order-items",
        "/api/v1/customers",
        "/api/v1/customers/{id}",
        "/api/v1/customers/{id}/sales-orders",
        "/api/v1/sales-orders",
        "/api/v1/sales-orders/{id}",
        "/api/v1/sales-orders/{id}/items",
        "/api/v1/sales-orders/{id}/shipments",
        "/api/v1/sales-order-items",
        "/api/v1/sales-order-items/{id}",
        "/api/v1/shipments",
        "/api/v1/shipments/{id}",
    ] {
        assert!(
            spec.contains(&format!("\"{expected_path}\"")),
            "OpenAPI spec missing Phase 6 path: {expected_path}"
        );
    }

    for expected_schema in [
        "PackagingTypeResponse",
        "PackagingRunResponse",
        "PackagedInventoryResponse",
        "CustomerResponse",
        "SalesOrderResponse",
        "SalesOrderItemResponse",
        "ShipmentResponse",
    ] {
        assert!(
            spec.contains(expected_schema),
            "OpenAPI spec missing Phase 6 schema: {expected_schema}"
        );
    }
}

#[test]
fn test_phase6_dto_domain_validations() {
    let bad_pkg_type = CreatePackagingTypeRequest {
        name: "16oz Can".into(),
        volume_ounces: Decimal::ZERO,
    };
    assert!(bad_pkg_type.validate().is_err());

    let bad_run_loc = CreatePackagingRunRequest {
        batch_id: 1,
        packaging_type_id: 1,
        run_date: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
        quantity_packaged: 24,
        warehouse_location: Some("   ".into()),
    };
    assert!(bad_run_loc.validate().is_err());

    let bad_customer = CreateCustomerRequest {
        name: "Taproom Co".into(),
        contact_email: "not-an-email".into(),
        shipping_address: "100 Main St".into(),
        billing_address: "100 Main St".into(),
    };
    assert!(bad_customer.validate().is_err());

    let bad_order = CreateSalesOrderRequest {
        customer_id: 1,
        order_date: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
        items: vec![CreateSalesOrderItemInput {
            packaged_inventory_id: 1,
            quantity_ordered: 0,
            unit_price: Decimal::from_str("45.00").unwrap(),
        }],
    };
    assert!(bad_order.validate().is_err());

    let bad_shipment = CreateShipmentRequest {
        order_id: 1,
        ship_date: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
        tracking_number: "   ".into(),
        carrier: "UPS".into(),
    };
    assert!(bad_shipment.validate().is_err());
}

#[tokio::test]
#[ignore = "requires running PostgreSQL instance"]
async fn test_phase6_packaging_and_sales_concurrency() {
    init_test_config();
    db::init(&config::get().db).await;

    let service = routers::service();
    let base = format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    );
    let (token, _) = jwt::get_token("test-user-id", UserRole::Admin).unwrap();
    let auth_header = format!("Bearer {token}");

    let mut cust_res = TestClient::post(format!("{base}/api/v1/customers"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "name": "Phase 6 Test Distributor",
            "contact_email": "orders@dist.example.com",
            "shipping_address": "100 Malt Way",
            "billing_address": "100 Malt Way"
        }))
        .send(&service)
        .await;
    assert_eq!(cust_res.status_code, Some(StatusCode::CREATED));
    let cust_id = cust_res.take_json::<Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();

    // Non-existent packaged_inventory_id -> 404 (and full transaction rollback)
    let missing_inv_order = TestClient::post(format!("{base}/api/v1/sales-orders"))
        .add_header("authorization", &auth_header, true)
        .json(&json!({
            "customer_id": cust_id,
            "order_date": "2026-11-30",
            "items": [{
                "packaged_inventory_id": 9999999,
                "quantity_ordered": 1,
                "unit_price": "50.00"
            }]
        }))
        .send(&service)
        .await;
    assert_eq!(missing_inv_order.status_code, Some(StatusCode::NOT_FOUND));

    let del = TestClient::delete(format!("{base}/api/v1/customers/{cust_id}"))
        .add_header("authorization", &auth_header, true)
        .send(&service)
        .await;
    assert_eq!(del.status_code, Some(StatusCode::OK));
}

#[tokio::test]
async fn test_openapi_spec_and_auth_guard_phase7() {
    init_test_config();
    let service = routers::service();
    let base = format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    );

    for path in [
        "/api/v1/batches/1/trace",
        "/api/v1/batches/1/audit",
        "/api/v1/packaged-inventory/1/trace",
        "/api/v1/inventory-lots/expiring",
    ] {
        let unauth_res = TestClient::get(format!("{base}{path}")).send(&service).await;
        assert_eq!(unauth_res.status_code, Some(StatusCode::UNAUTHORIZED));
    }

    let scalar_res = TestClient::get(format!("{base}/scalar")).send(&service).await;
    assert_eq!(scalar_res.status_code, Some(StatusCode::OK));

    let mut oapi_res = TestClient::get(format!("{base}/api-doc/openapi.json"))
        .send(&service)
        .await;
    assert_eq!(oapi_res.status_code, Some(StatusCode::OK));
    let spec = oapi_res.take_string().await.unwrap();

    for expected_path in [
        "/api/v1/batches/{id}/trace",
        "/api/v1/batches/{id}/audit",
        "/api/v1/packaged-inventory/{id}/trace",
        "/api/v1/inventory-lots/expiring",
    ] {
        assert!(
            spec.contains(&format!("\"{expected_path}\"")),
            "OpenAPI spec missing Phase 7 path: {expected_path}"
        );
    }

    for expected_schema in [
        "BatchTraceResponse",
        "PackagedInventoryTraceResponse",
        "BatchAuditResponse",
        "TraceRecipeDetail",
        "TraceDryHoppingAddition",
        "BatchAuditTargets",
        "BatchAuditActuals",
        "BatchAuditQaSummary",
        "BatchAuditWasteSummary",
    ] {
        assert!(
            spec.contains(expected_schema),
            "OpenAPI spec missing Phase 7 schema: {expected_schema}"
        );
    }
}

#[tokio::test]
#[ignore = "requires running PostgreSQL instance"]
async fn test_phase7_traceability_and_audit_workflows() {
    init_test_config();
    db::init(&config::get().db).await;

    let service = routers::service();
    let base = format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    );
    let (token, _) = jwt::get_token("test-user-id", UserRole::Admin).unwrap();
    let auth_header = format!("Bearer {token}");

    for path in [
        "/api/v1/batches/9999999/trace",
        "/api/v1/batches/9999999/audit",
        "/api/v1/packaged-inventory/9999999/trace",
    ] {
        let res = TestClient::get(format!("{base}{path}"))
            .add_header("authorization", &auth_header, true)
            .send(&service)
            .await;
        assert_eq!(res.status_code, Some(StatusCode::NOT_FOUND));
    }
}

#[tokio::test]
async fn test_phase8_jwt_role_claims_and_rbac_enforcement() {
    use std::str::FromStr;

    assert_eq!(UserRole::from_str("admin").unwrap(), UserRole::Admin);
    assert_eq!(UserRole::from_str("EMPLOYEE").unwrap(), UserRole::Employee);
    assert!(UserRole::from_str("superuser").is_err());

    init_test_config();
    let service = routers::service();
    let base = format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    );

    // Unauthenticated requests to self-service & admin routes -> 401
    for (method, path) in [
        ("GET", "/api/auth/me"),
        ("POST", "/api/auth/change-password"),
        ("GET", "/api/v1/admin/users"),
        ("GET", "/api/users"),
    ] {
        let res = match method {
            "POST" => TestClient::post(format!("{base}{path}"))
                .json(&json!({}))
                .send(&service)
                .await,
            _ => TestClient::get(format!("{base}{path}")).send(&service).await,
        };
        assert_eq!(res.status_code, Some(StatusCode::UNAUTHORIZED));
    }

    // Employee token hitting admin-only routes -> 403 Forbidden
    let (emp_token, _) = jwt::get_token("emp-test-id", UserRole::Employee).unwrap();
    let emp_auth = format!("Bearer {emp_token}");

    for path in ["/api/v1/admin/users", "/api/users"] {
        let res = TestClient::get(format!("{base}{path}"))
            .add_header("authorization", &emp_auth, true)
            .send(&service)
            .await;
        assert_eq!(res.status_code, Some(StatusCode::FORBIDDEN));
    }

    for path in ["/api/v1/breweries", "/api/v1/customers", "/api/v1/admin/users"] {
        let res = TestClient::post(format!("{base}{path}"))
            .add_header("authorization", &emp_auth, true)
            .json(&json!({}))
            .send(&service)
            .await;
        assert_eq!(res.status_code, Some(StatusCode::FORBIDDEN));
    }

    let patch_recipe = TestClient::patch(format!("{base}/api/v1/recipes/1"))
        .add_header("authorization", &emp_auth, true)
        .json(&json!({}))
        .send(&service)
        .await;
    assert_eq!(patch_recipe.status_code, Some(StatusCode::FORBIDDEN));

    for del_path in [
        "/api/v1/batches/1",
        "/api/v1/sales-orders/1",
        "/api/v1/inventory-lots/1",
        "/api/v1/lab-tests/1",
    ] {
        let res = TestClient::delete(format!("{base}{del_path}"))
            .add_header("authorization", &emp_auth, true)
            .send(&service)
            .await;
        assert_eq!(res.status_code, Some(StatusCode::FORBIDDEN));
    }

    // OpenAPI spec includes Phase 8 routes and schemas
    let mut oapi_res = TestClient::get(format!("{base}/api-doc/openapi.json"))
        .send(&service)
        .await;
    assert_eq!(oapi_res.status_code, Some(StatusCode::OK));
    let spec = oapi_res.take_string().await.unwrap();

    for expected_path in [
        "/api/auth/me",
        "/api/auth/change-password",
        "/api/v1/admin/users",
        "/api/v1/admin/users/{user_id}",
    ] {
        assert!(
            spec.contains(&format!("\"{expected_path}\"")),
            "OpenAPI spec missing Phase 8 path: {expected_path}"
        );
    }

    for expected_schema in [
        "UserRole",
        "ChangePasswordRequest",
        "AdminUpdateUserRequest",
        "LoginOutData",
        "SafeUser",
    ] {
        assert!(
            spec.contains(expected_schema),
            "OpenAPI spec missing Phase 8 schema: {expected_schema}"
        );
    }
}

#[tokio::test]
#[ignore = "requires running PostgreSQL instance"]
async fn test_phase8_auth_and_admin_users_workflows() {
    init_test_config();
    db::init(&config::get().db).await;

    let service = routers::service();
    let base = format!(
        "http://{}",
        config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
    );
    let (admin_token, _) = jwt::get_token("test-admin-id", UserRole::Admin).unwrap();
    let admin_auth = format!("Bearer {admin_token}");

    // Create an inactive employee user via /api/v1/admin/users
    let mut create_res = TestClient::post(format!("{base}/api/v1/admin/users"))
        .add_header("authorization", &admin_auth, true)
        .json(&json!({
            "username": "phase8_emp",
            "password": "password123",
            "role": "employee",
            "is_active": false
        }))
        .send(&service)
        .await;
    assert_eq!(create_res.status_code, Some(StatusCode::CREATED));
    let created_json: Value = create_res.take_json().await.unwrap();
    let uid = created_json["id"].as_str().unwrap().to_owned();
    assert_eq!(created_json["role"], "employee");
    assert_eq!(created_json["is_active"], false);

    // Inactive user login -> 403 Forbidden
    let inactive_login = TestClient::post(format!("{base}/api/login"))
        .json(&json!({
            "username": "phase8_emp",
            "password": "password123"
        }))
        .send(&service)
        .await;
    assert_eq!(inactive_login.status_code, Some(StatusCode::FORBIDDEN));

    // Activate user, login, call /api/auth/me & /api/auth/change-password
    let patch_res = TestClient::patch(format!("{base}/api/v1/admin/users/{uid}"))
        .add_header("authorization", &admin_auth, true)
        .json(&json!({ "is_active": true }))
        .send(&service)
        .await;
    assert_eq!(patch_res.status_code, Some(StatusCode::OK));

    let mut login_res = TestClient::post(format!("{base}/api/login"))
        .json(&json!({
            "username": "phase8_emp",
            "password": "password123"
        }))
        .send(&service)
        .await;
    assert_eq!(login_res.status_code, Some(StatusCode::OK));
    let login_json: Value = login_res.take_json().await.unwrap();
    let emp_jwt = login_json["token"].as_str().unwrap();
    let emp_auth = format!("Bearer {emp_jwt}");

    let mut me_res = TestClient::get(format!("{base}/api/auth/me"))
        .add_header("authorization", &emp_auth, true)
        .send(&service)
        .await;
    assert_eq!(me_res.status_code, Some(StatusCode::OK));
    assert_eq!(me_res.take_json::<Value>().await.unwrap()["username"], "phase8_emp");

    // Self-deletion guard -> 400 Bad Request
    let (self_admin_token, _) = jwt::get_token(&uid, UserRole::Admin).unwrap();
    let self_del = TestClient::delete(format!("{base}/api/v1/admin/users/{uid}"))
        .add_header("authorization", format!("Bearer {self_admin_token}"), true)
        .send(&service)
        .await;
    assert_eq!(self_del.status_code, Some(StatusCode::BAD_REQUEST));

    // Cleanup
    let del_res = TestClient::delete(format!("{base}/api/v1/admin/users/{uid}"))
        .add_header("authorization", &admin_auth, true)
        .send(&service)
        .await;
    assert_eq!(del_res.status_code, Some(StatusCode::OK));
}
