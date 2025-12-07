
use super::*;


pub struct Stop;


#[derive(Debug, Deserialize)]
pub struct StopReq {
    edge_code: String,
}


impl ExecSql<StopReq> for Stop {
    async fn handle_post_with_redis_cli(
        _cfg: Extension<Arc<Config>>,
        rds: Extension<Arc<Client>>,
        params: Result<Json<StopReq>, JsonRejection>
    ) -> Result<Json<Value>, AppError> {
        let Json(prms) = params?;
        let mut cli = rds.get_multiplexed_async_connection().await?;
        let ip: String = cli.get(format!(
            "app_uv_edge_ip_{}", prms.edge_code
        )).await?;
        Ok(Json(post_data(
            &format!("http://{ip}/stop"), 
            json!({})
        ).await?))
    }
}