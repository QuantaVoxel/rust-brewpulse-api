use std::sync::Once;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use salvo::http::StatusCode;
use salvo::test::{ResponseExt, TestClient};
use serde_json::{json, Value};
use std::str::FromStr;
use validator::Validate;

use crate::dtos::v1::inventory::suppliers::CreateSupplierRequest;
use crate::dtos::v1::formulation::recipes::CreateRecipeRequest;
use crate::dtos::v1::formulation::yeast_strains::CreateYeastStrainRequest;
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
    let (token, _) = jwt::get_token("test-user-id").unwrap();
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
