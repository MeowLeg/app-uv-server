use super::*;
pub mod login;
pub mod register;
pub mod msg;
pub mod get_edges_info;
pub mod get_edges_length;
pub mod get_edge_config;
pub mod get_edge_msgs;
pub mod get_set_configs;
pub mod get_set_config_detail;
pub mod reload;
pub mod start;
pub mod stop;
pub mod modify_config_items;
pub mod get_server_edges;
pub mod copy_edge;
pub mod edge_summary;

use std::error::Error;
use std::sync::Arc;
use axum::{
    Json,
    response::{
        Response as Ax_Response,
        IntoResponse,
    },
    http::StatusCode as Ax_StatusCode,
    extract::{
        Query,
        Extension,
        rejection::JsonRejection,
    }
};
use serde_json::{
    Value,
    json
};
use sqlx::{
    Connection,
    sqlite::Sqlite,
    FromRow,
    SqliteConnection,
};


#[derive(Debug)]
pub struct AppError(Box<dyn Error+Send+Sync>);

impl IntoResponse for AppError {
    fn into_response(self) -> Ax_Response {
        let j = json!({
            "success": false,
            "errMsg": format!("{}", self.0),
            "data": "",
        }).to_string();
        Ax_Response::builder()
            .status(Ax_StatusCode::OK)
            .header("Content-Type", "application/json")
            .body(j.into()).unwrap()
    }
}

impl<E> From<E> for AppError
    where
        E: Into<Box<dyn Error+Send+Sync>>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}


#[allow(dead_code)]
pub trait ExecSql<T> {
    async fn handle_post(
        _cfg_info: Extension<Arc<Config>>,
        _params: Result<Json<T>, JsonRejection>
    ) -> Result<Json<Value>, AppError> {
        Ok(Json(json!({})))
    }

    async fn handle_post_with_header_and_redis_cli(
        _headers: http::HeaderMap,
        _cfg_info: Extension<Arc<Config>>,
        _redis_cli: Extension<Arc<Client>>,
        _params: Result<Json<T>, JsonRejection>
    ) -> Result<Json<Value>, AppError> {
        Ok(Json(json!({})))
    }

    async fn handle_post_with_redis_cli(
        _cfg_info: Extension<Arc<Config>>,
        _redis_cli: Extension<Arc<Client>>,
        _params: Result<Json<T>, JsonRejection>
    ) -> Result<Json<Value>, AppError> {
        Ok(Json(json!({})))
    }

    async fn handle_get(
        _cfg_info: Extension<Arc<Config>>,
        _params: Option<Query<T>>
    ) -> Result<Json<Value>, AppError> {
        Ok(Json(json!({})))
    }

    async fn handle_get_with_headers(
        _headers: http::HeaderMap,
        _cfg_info: Extension<Arc<Config>>,
        _params: Option<Query<T>>
    ) -> Result<Json<Value>, AppError> {
        Ok(Json(json!({})))
    }

    async fn handle_get_with_headers_and_redis_cli(
        _headers: http::HeaderMap,
        _cfg_info: Extension<Arc<Config>>,
        _redis_cli: Extension<Arc<Client>>,
        _params: Option<Query<T>>
    ) -> Result<Json<Value>, AppError> {
        Ok(Json(json!({})))
    }
}

#[allow(dead_code)]
pub async fn post_data(sms_server_url: &str, payload: Value) -> Result<Value, AppError>{
    let cli = reqwest::Client::new();
    match cli.post(sms_server_url)
        .json(&payload)
        .send()
        .await {
            Ok(resp) => {
                let t = resp.text().await?;
                serde_json::from_str(&t).map_err(|e| AppError(e.into()))
            },
            Err(e) => {
                Err(e.into())
            }
        }
}
