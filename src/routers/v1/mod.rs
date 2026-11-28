use salvo::prelude::*;

pub mod breweries;
pub mod departments;
pub mod employees;
pub mod equipment;
pub mod equipment_types;
pub mod maintenance_logs;

pub fn router() -> Router {
    Router::new()
        .push(breweries::router())
        .push(departments::router())
        .push(employees::router())
        .push(equipment_types::router())
        .push(equipment::router())
        .push(maintenance_logs::router())
}

#[cfg(test)]
mod tests {
    use salvo::http::StatusCode;
    use salvo::prelude::*;
    use salvo::test::{ResponseExt, TestClient};
    use serde_json::{json, Value};

    use crate::{config, db, hoops::jwt, routers};

    #[tokio::test]
    async fn test_phase2_openapi_and_auth_guard() {
        config::init();
        let service = Service::new(routers::root());
        let base = format!(
            "http://{}",
            config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
        );

        let unauth_res = TestClient::get(format!("{base}/api/v1/breweries"))
            .send(&service)
            .await;
        assert_eq!(unauth_res.status_code, Some(StatusCode::UNAUTHORIZED));

        let mut oapi_res = TestClient::get(format!("{base}/api-doc/openapi.json"))
            .send(&service)
            .await;
        assert_eq!(oapi_res.status_code, Some(StatusCode::OK));
        let spec = oapi_res.take_string().await.unwrap();
        for expected_path in [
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
        ] {
            assert!(
                spec.contains(&format!("\"{expected_path}\"")),
                "OpenAPI spec missing path: {expected_path}"
            );
        }
    }

    #[tokio::test]
    #[ignore = "requires running PostgreSQL instance"]
    async fn test_phase2_crud_filtering_nested_and_errors() {
        config::init();
        db::init(&config::get().db).await;

        let service = Service::new(routers::root());
        let base = format!(
            "http://{}",
            config::get().listen_addr.replace("0.0.0.0", "127.0.0.1")
        );
        let (token, _) = jwt::get_token("test-user-id").unwrap();
        let auth_header = format!("Bearer {token}");

        let mut health_res = TestClient::get(format!("{base}/health"))
            .send(&service)
            .await;
        assert_eq!(health_res.status_code, Some(StatusCode::OK));
        let health_json: Value = health_res.take_json().await.unwrap();
        assert_eq!(health_json["status"], "ok");
        assert_eq!(health_json["database"], "ok");

        let mut res = TestClient::post(format!("{base}/api/v1/breweries"))
            .add_header("authorization", &auth_header, true)
            .json(&json!({
                "name": "Phase2 Test Brewery",
                "address": "123 Hops Way",
                "city": "Portland",
                "state": "OR"
            }))
            .send(&service)
            .await;
        assert_eq!(res.status_code, Some(StatusCode::CREATED));
        let brewery: Value = res.take_json().await.unwrap();
        let brewery_id = brewery["id"].as_i64().unwrap();

        let bad_res = TestClient::post(format!("{base}/api/v1/breweries"))
            .add_header("authorization", &auth_header, true)
            .json(&json!({
                "name": "   ",
                "address": "123 Hops Way",
                "city": "Portland",
                "state": "OR"
            }))
            .send(&service)
            .await;
        assert_eq!(bad_res.status_code, Some(StatusCode::BAD_REQUEST));

        let mut list_res = TestClient::get(format!(
            "{base}/api/v1/breweries?city=Portland&state=OR&sort=-id&page=1&per_page=10"
        ))
        .add_header("authorization", &auth_header, true)
        .send(&service)
        .await;
        assert_eq!(list_res.status_code, Some(StatusCode::OK));
        let list_json: Value = list_res.take_json().await.unwrap();
        assert!(list_json["total"].as_u64().unwrap() >= 1);

        let bad_sort = TestClient::get(format!("{base}/api/v1/breweries?sort=nonexistent"))
            .add_header("authorization", &auth_header, true)
            .send(&service)
            .await;
        assert_eq!(bad_sort.status_code, Some(StatusCode::BAD_REQUEST));

        let mut patch_res = TestClient::patch(format!("{base}/api/v1/breweries/{brewery_id}"))
            .add_header("authorization", &auth_header, true)
            .json(&json!({ "city": "Bend" }))
            .send(&service)
            .await;
        assert_eq!(patch_res.status_code, Some(StatusCode::OK));
        let patched_brewery: Value = patch_res.take_json().await.unwrap();
        assert_eq!(patched_brewery["city"], "Bend");

        let mut dept_res = TestClient::post(format!("{base}/api/v1/departments"))
            .add_header("authorization", &auth_header, true)
            .json(&json!({
                "brewery_id": brewery_id,
                "name": "Cellar Ops"
            }))
            .send(&service)
            .await;
        assert_eq!(dept_res.status_code, Some(StatusCode::CREATED));
        let dept: Value = dept_res.take_json().await.unwrap();
        let dept_id = dept["id"].as_i64().unwrap();

        let mut fk_conflict = TestClient::delete(format!("{base}/api/v1/breweries/{brewery_id}"))
            .add_header("authorization", &auth_header, true)
            .send(&service)
            .await;
        assert_eq!(fk_conflict.status_code, Some(StatusCode::CONFLICT));
        let fk_err: Value = fk_conflict.take_json().await.unwrap();
        assert_eq!(fk_err["error"]["code"], 409);

        let mut nested_depts =
            TestClient::get(format!("{base}/api/v1/breweries/{brewery_id}/departments"))
                .add_header("authorization", &auth_header, true)
                .send(&service)
                .await;
        assert_eq!(nested_depts.status_code, Some(StatusCode::OK));
        let nested_depts_json: Value = nested_depts.take_json().await.unwrap();
        assert_eq!(nested_depts_json["total"], 1);

        let mut emp_res = TestClient::post(format!("{base}/api/v1/employees"))
            .add_header("authorization", &auth_header, true)
            .json(&json!({
                "department_id": dept_id,
                "first_name": "Ada",
                "last_name": "Brewer",
                "role": "Cellar Lead"
            }))
            .send(&service)
            .await;
        assert_eq!(emp_res.status_code, Some(StatusCode::CREATED));
        let emp: Value = emp_res.take_json().await.unwrap();
        let emp_id = emp["id"].as_i64().unwrap();

        let mut nested_emps =
            TestClient::get(format!("{base}/api/v1/departments/{dept_id}/employees"))
                .add_header("authorization", &auth_header, true)
                .send(&service)
                .await;
        assert_eq!(nested_emps.status_code, Some(StatusCode::OK));
        assert_eq!(nested_emps.take_json::<Value>().await.unwrap()["total"], 1);

        let mut eq_type_res = TestClient::post(format!("{base}/api/v1/equipment-types"))
            .add_header("authorization", &auth_header, true)
            .json(&json!({
                "name": "Fermenter",
                "description": "Conical stainless steel fermenter"
            }))
            .send(&service)
            .await;
        assert_eq!(eq_type_res.status_code, Some(StatusCode::CREATED));
        let eq_type: Value = eq_type_res.take_json().await.unwrap();
        let eq_type_id = eq_type["id"].as_i64().unwrap();

        let mut eq_res = TestClient::post(format!("{base}/api/v1/equipment"))
            .add_header("authorization", &auth_header, true)
            .json(&json!({
                "brewery_id": brewery_id,
                "type_id": eq_type_id,
                "name": "FV-01",
                "capacity_gallons": "500.50"
            }))
            .send(&service)
            .await;
        assert_eq!(eq_res.status_code, Some(StatusCode::CREATED));
        let eq: Value = eq_res.take_json().await.unwrap();
        let eq_id = eq["id"].as_i64().unwrap();

        let mut maint_res = TestClient::post(format!("{base}/api/v1/maintenance-logs"))
            .add_header("authorization", &auth_header, true)
            .json(&json!({
                "equipment_id": eq_id,
                "employee_id": emp_id,
                "maintenance_date": "2026-11-28",
                "description": "Replaced pressure relief valve",
                "cost": "149.95"
            }))
            .send(&service)
            .await;
        assert_eq!(maint_res.status_code, Some(StatusCode::CREATED));
        let maint: Value = maint_res.take_json().await.unwrap();
        let maint_id = maint["id"].as_i64().unwrap();

        let mut maint_list = TestClient::get(format!(
            "{base}/api/v1/maintenance-logs?equipment_id={eq_id}&start_date=2026-11-01&end_date=2026-11-30"
        ))
        .add_header("authorization", &auth_header, true)
        .send(&service)
        .await;
        assert_eq!(maint_list.status_code, Some(StatusCode::OK));
        assert_eq!(maint_list.take_json::<Value>().await.unwrap()["total"], 1);

        let bad_range = TestClient::get(format!(
            "{base}/api/v1/maintenance-logs?start_date=2026-12-01&end_date=2026-11-01"
        ))
        .add_header("authorization", &auth_header, true)
        .send(&service)
        .await;
        assert_eq!(bad_range.status_code, Some(StatusCode::BAD_REQUEST));

        for nested_url in [
            format!("{base}/api/v1/breweries/{brewery_id}/equipment"),
            format!("{base}/api/v1/equipment-types/{eq_type_id}/equipment"),
            format!("{base}/api/v1/employees/{emp_id}/maintenance-logs"),
            format!("{base}/api/v1/employees/{emp_id}/lab-tests"),
            format!("{base}/api/v1/employees/{emp_id}/sensory-results"),
            format!("{base}/api/v1/employees/{emp_id}/waste-logs"),
            format!("{base}/api/v1/equipment/{eq_id}/maintenance-logs"),
            format!("{base}/api/v1/equipment/{eq_id}/fermentation-logs"),
            format!("{base}/api/v1/equipment/{eq_id}/bright-tank-logs"),
        ] {
            let r = TestClient::get(nested_url)
                .add_header("authorization", &auth_header, true)
                .send(&service)
                .await;
            assert_eq!(r.status_code, Some(StatusCode::OK));
        }

        let not_found_res = TestClient::get(format!("{base}/api/v1/breweries/999999/departments"))
            .add_header("authorization", &auth_header, true)
            .send(&service)
            .await;
        assert_eq!(not_found_res.status_code, Some(StatusCode::NOT_FOUND));

        for del_url in [
            format!("{base}/api/v1/maintenance-logs/{maint_id}"),
            format!("{base}/api/v1/equipment/{eq_id}"),
            format!("{base}/api/v1/equipment-types/{eq_type_id}"),
            format!("{base}/api/v1/employees/{emp_id}"),
            format!("{base}/api/v1/departments/{dept_id}"),
            format!("{base}/api/v1/breweries/{brewery_id}"),
        ] {
            let r = TestClient::delete(del_url)
                .add_header("authorization", &auth_header, true)
                .send(&service)
                .await;
            assert_eq!(r.status_code, Some(StatusCode::OK));
        }

        let gone_res = TestClient::delete(format!("{base}/api/v1/breweries/{brewery_id}"))
            .add_header("authorization", &auth_header, true)
            .send(&service)
            .await;
        assert_eq!(gone_res.status_code, Some(StatusCode::NOT_FOUND));
    }
}
