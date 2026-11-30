use salvo::catcher::Catcher;
use salvo::http::{ParseError, ResBody, StatusCode, StatusError};
use salvo::oapi::{self, EndpointOutRegister, ToSchema};
use salvo::prelude::*;
use sea_orm::{DbErr, RuntimeErr};
use serde::Serialize;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("public: `{0}`")]
    Public(String),
    #[error("internal: `{0}`")]
    Internal(String),
    #[error("bad request: `{0}`")]
    BadRequest(String),
    #[error("not found: `{0}`")]
    NotFound(String),
    #[error("conflict: `{0}`")]
    Conflict(String),
    #[error("salvo internal error: `{0}`")]
    Salvo(#[from] ::salvo::Error),
    #[error("http status error: `{0}`")]
    HttpStatus(#[from] StatusError),
    #[error("http parse error:`{0}`")]
    HttpParse(#[from] ParseError),
    #[error("anyhow error:`{0}`")]
    Anyhow(#[from] anyhow::Error),
    #[error("seaorm db error:`{0}`")]
    Seaorm(#[from] DbErr),
    #[error("validation error:`{0}`")]
    Validation(#[from] validator::ValidationErrors),
}

#[allow(dead_code)]
impl AppError {
    pub fn public<S: Into<String>>(msg: S) -> Self {
        Self::Public(msg.into())
    }

    pub fn internal<S: Into<String>>(msg: S) -> Self {
        Self::Internal(msg.into())
    }

    pub fn bad_request<S: Into<String>>(msg: S) -> Self {
        Self::BadRequest(msg.into())
    }

    pub fn not_found<S: Into<String>>(msg: S) -> Self {
        Self::NotFound(msg.into())
    }

    pub fn conflict<S: Into<String>>(msg: S) -> Self {
        Self::Conflict(msg.into())
    }
}

#[derive(Serialize)]
struct ErrorEnvelope<'a> {
    error: ErrorBody<'a>,
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    code: u16,
    name: &'a str,
    brief: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<&'a str>,
}

fn map_db_err(err: DbErr) -> StatusError {
    match &err {
        DbErr::RecordNotFound(msg) => StatusError::not_found()
            .brief("Resource not found")
            .detail(msg.clone()),
        DbErr::Exec(RuntimeErr::SqlxError(sqlx_err))
        | DbErr::Query(RuntimeErr::SqlxError(sqlx_err)) => {
            if let Some(db_err) = sqlx_err.as_database_error() {
                let code = db_err.code().unwrap_or_default();
                let msg = db_err.message().to_string();
                match code.as_ref() {
                    // unique_violation
                    "23505" => StatusError::conflict()
                        .brief("Resource already exists")
                        .detail(msg),
                    // foreign_key_violation / restrict_violation
                    "23503" | "23001" => StatusError::conflict()
                        .brief("Foreign key constraint violation")
                        .detail(msg),
                    // check_violation
                    "23514" => StatusError::bad_request()
                        .brief("Check constraint violation")
                        .detail(msg),
                    // not_null_violation
                    "23502" => StatusError::bad_request()
                        .brief("Missing required field")
                        .detail(msg),
                    // invalid_text_representation / numeric_value_out_of_range
                    "22P02" | "22003" => StatusError::bad_request()
                        .brief("Invalid input value or out of numeric range")
                        .detail(msg),
                    _ => {
                        tracing::error!(error = ?err, pg_code = %code, "database error");
                        StatusError::internal_server_error().brief("Database error")
                    }
                }
            } else {
                tracing::error!(error = ?err, "database sqlx error");
                StatusError::internal_server_error().brief("Database error")
            }
        }
        _ => {
            tracing::error!(error = ?err, "database error");
            StatusError::internal_server_error().brief("Database error")
        }
    }
}

fn render_status_error_json(res: &mut Response, err: &StatusError) {
    res.status_code(err.code);
    res.render(Json(ErrorEnvelope {
        error: ErrorBody {
            code: err.code.as_u16(),
            name: &err.name,
            brief: &err.brief,
            detail: err.detail.as_deref(),
        },
    }));
}

#[handler]
async fn json_error_catcher(res: &mut Response, ctrl: &mut FlowCtrl) {
    match &res.body {
        ResBody::Once(_) | ResBody::Chunks(_) => {
            ctrl.skip_rest();
            return;
        }
        ResBody::Error(err) => {
            let err_snapshot = StatusError::from_code(err.code)
                .unwrap_or_else(StatusError::internal_server_error)
                .brief(err.brief.clone());
            let err_snapshot = if let Some(detail) = &err.detail {
                err_snapshot.detail(detail.clone())
            } else {
                err_snapshot
            };
            render_status_error_json(res, &err_snapshot);
        }
        _ => {
            let status = res.status_code.unwrap_or(StatusCode::NOT_FOUND);
            let err = StatusError::from_code(status)
                .unwrap_or_else(StatusError::internal_server_error);
            render_status_error_json(res, &err);
        }
    }
    ctrl.skip_rest();
}

pub fn json_catcher() -> Catcher {
    Catcher::default().hoop(json_error_catcher)
}

#[async_trait]
impl Writer for AppError {
    async fn write(mut self, _req: &mut Request, _depot: &mut Depot, res: &mut Response) {
        let data = match self {
            Self::Salvo(e) => {
                tracing::error!(error = ?e, "salvo error");
                StatusError::internal_server_error().brief("Unknown error happened in salvo.")
            }
            Self::Public(msg) => StatusError::internal_server_error().brief(msg),
            Self::Internal(msg) => {
                tracing::error!(msg = msg, "internal error");
                StatusError::internal_server_error()
            }
            Self::BadRequest(msg) => StatusError::bad_request().brief(msg),
            Self::NotFound(msg) => StatusError::not_found().brief(msg),
            Self::Conflict(msg) => StatusError::conflict().brief(msg),
            Self::HttpStatus(e) => e,
            Self::HttpParse(e) => StatusError::bad_request()
                .brief("Invalid request payload or parameters")
                .detail(e.to_string()),
            Self::Validation(e) => StatusError::bad_request()
                .brief("Validation failed")
                .detail(e.to_string()),
            Self::Seaorm(e) => map_db_err(e),
            Self::Anyhow(e) => {
                tracing::error!(error = ?e, "internal anyhow error");
                StatusError::internal_server_error().brief("Internal server error")
            }
        };
        render_status_error_json(res, &data);
    }
}

impl EndpointOutRegister for AppError {
    fn register(components: &mut salvo::oapi::Components, operation: &mut salvo::oapi::Operation) {
        operation.responses.insert(
            StatusCode::BAD_REQUEST.as_str(),
            oapi::Response::new("Bad request")
                .add_content("application/json", StatusError::to_schema(components)),
        );
        operation.responses.insert(
            StatusCode::NOT_FOUND.as_str(),
            oapi::Response::new("Not found")
                .add_content("application/json", StatusError::to_schema(components)),
        );
        operation.responses.insert(
            StatusCode::CONFLICT.as_str(),
            oapi::Response::new("Conflict")
                .add_content("application/json", StatusError::to_schema(components)),
        );
        operation.responses.insert(
            StatusCode::INTERNAL_SERVER_ERROR.as_str(),
            oapi::Response::new("Internal server error")
                .add_content("application/json", StatusError::to_schema(components)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use salvo::test::ResponseExt;
    use sea_orm::DbErr;
    use validator::Validate;

    #[derive(Validate)]
    struct DummyPayload {
        #[validate(length(min = 3))]
        name: String,
    }

    #[tokio::test]
    async fn test_app_error_status_mapping() {
        let mut req = Request::new();
        let mut depot = Depot::new();

        let validation_err = DummyPayload {
            name: "a".to_owned(),
        }
        .validate()
        .unwrap_err();

        let cases = vec![
            (AppError::bad_request("bad"), StatusCode::BAD_REQUEST),
            (AppError::Validation(validation_err), StatusCode::BAD_REQUEST),
            (
                AppError::HttpParse(ParseError::InvalidContentType),
                StatusCode::BAD_REQUEST,
            ),
            (AppError::not_found("missing"), StatusCode::NOT_FOUND),
            (AppError::conflict("dup"), StatusCode::CONFLICT),
            (
                AppError::Seaorm(DbErr::RecordNotFound("row missing".into())),
                StatusCode::NOT_FOUND,
            ),
        ];

        for (err, expected_code) in cases {
            let mut res = Response::new();
            err.write(&mut req, &mut depot, &mut res).await;
            assert_eq!(res.status_code, Some(expected_code));
            let body = res.take_string().await.unwrap();
            assert!(body.contains("\"error\""));
            assert!(body.contains(&format!("\"code\":{}", expected_code.as_u16())));
        }
    }
}
