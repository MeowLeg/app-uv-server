use http::HeaderMap;

use super::*;

pub struct Register;

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    edge_code: String,
    edge_ip: String,
    lib_config: app_uv_lib::Config,
}


impl ExecSql<RegisterRequest> for Register {
    async fn handle_post_with_header_and_redis_cli(
        header: HeaderMap,
        Extension(cfg): Extension<Arc<Config>>,
        rds: Extension<Arc<Client>>,
        params: Result<Json<RegisterRequest>, JsonRejection>,
    ) -> Result<Json<Value>, AppError> {
        let Json(prms) = params?;
        let mut rds_conn = rds.get_multiplexed_async_connection().await?;
        let mut edge_ip = prms.edge_ip;
        if let Some(ip_) = header.get("X-Real-IP").and_then(|v| v.to_str().ok()) {
            let mut ips = edge_ip.split(":").collect::<Vec<_>>();
            ips[0] = ip_;
            edge_ip = ips.join(":");
        }

        let mut pipe = Pipeline::new();
        pipe.set_ex(
            format!("app_uv_edge_ip_{}", &prms.edge_code),
            edge_ip,
            cfg.expire_time
        );
        pipe.set_ex(
            format!("app_uv_edge_config_{}", &prms.edge_code),
            serde_json::to_string_pretty(&prms.lib_config)?,
            cfg.expire_time
        );
        let data: ((), ()) = pipe.query_async(&mut rds_conn).await?;

        Ok(Json(json!({
            "success": true,
            "errMsg": "register successful",
            "data": data
        })))
    }
}