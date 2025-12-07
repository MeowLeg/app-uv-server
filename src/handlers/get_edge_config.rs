use super::*;

pub struct GetEdgeConfig;


#[derive(Debug, Deserialize)]
pub struct GetEdgeConfigReq {
    code: String,
}

#[derive(Debug, FromRow, Serialize)]
struct EdgeInfo{
    runnable: i32,
    db_path: String,
    app_id: String,
    mu_jing_id: String,
    tide_app_id: String,
    svr_url_1: String,
    svr_url_2: String,
    svr_url_out: String,
    zs_news_url: String,
    channel_id: String,
    channel_name: String,
    home_page_object_id: String,
    news_list_len: i32,
    channel_stay_base_time: f32,
    channel_stay_variable_time: f32,
    pkg_name: String,
    app_version: String,
    lib_version: String,
    carrier: String,
    task_num: u32,
    news_stay_base_duration: f32,
    news_stay_variable_duration: f32,
    old_share_domain_name: String,
    share_domain_name: String,
    usage: String,
    out_info_loop_itvl: f32,
    out_info_refresh_articles_itvl: f32,
    out_info_inner_send_itvl: f32,
    operation_distribution: String,
    void_out_loop_itvl: f32,
    void_uv_loop_itvl: f32,
    void_duration_loop_itvl: f32,
    void_default_loop_itvl: f32,

    trade_no: String,
    secret: String,
} 

impl ExecSql<GetEdgeConfigReq> for GetEdgeConfig {
    // deprecated
    // async fn handle_get_with_headers_and_redis_cli(
    //     _headers: http::HeaderMap,
    //     _cfg_info: Extension<Arc<Config>>,
    //     rds: Extension<Arc<Client>>,
    //     params: Option<Query<GetEdgeConfigReq>>
    // ) -> Result<Json<Value>, AppError> {
    //     if let Some(Query(prms)) = params {
    //         let mut cli = rds.get_multiplexed_async_connection().await?;
    //         let ip: String = cli.get(format!(
    //             "app_uv_edge_ip_{}", prms.code
    //         )).await?;
    //         let resp = reqwest::get(
    //             &format!("http://{}/get_config", ip)
    //         ).await?;
    //         let body = resp.text().await?;
    //         let json: Value = serde_json::from_str(&body)?;
    //         return Ok(Json(json));
    //     }
    //     Ok(Json(json!({
    //         "success": false,
    //         "errMsg": "",
    //         "data": ""
    //     })))
    // }

    async fn handle_get(
        cfg: Extension<Arc<Config>>,
        prms: Option<Query<GetEdgeConfigReq>>
    ) -> Result<Json<Value>, AppError> { let prms = match prms {
            Some(Query(p)) => p,
            None => {
                return Err("no parameter".into())
            }
        };
        let mut conn = SqliteConnection::connect(&cfg.db_path).await?;
        let r = sqlx::query_as::<Sqlite, EdgeInfo>(
            "select * from edge_info_v where code = ?"
        )
            .bind(&prms.code)
            .fetch_one(&mut conn)
            .await?;
        let ops = sqlx::query_as::<Sqlite, app_uv_lib::OperationPosition>(
        r#"
                select * from operation_position where app_id =
                (select app_id from app_info where edge_code = ?)
            "#)
            .bind(&prms.code)
            .fetch_all(&mut conn)
            .await?;
        let c = app_uv_lib::Config {
            runnable: r.runnable == 1,
            db_path: r.db_path,
            app_id: r.app_id,
            mu_jing_id: r.mu_jing_id,
            tide_app_id: r.tide_app_id,
            svr_url_1: r.svr_url_1,
            svr_url_2: r.svr_url_2,
            svr_url_out: r.svr_url_out,
            zs_news_url: r.zs_news_url,
            channel_id: r.channel_id,
            channel_name: r.channel_name,
            home_page_object_id: r.home_page_object_id,
            news_list_len: r.news_list_len as usize,
            channel_stay_base_time: r.channel_stay_base_time,
            channel_stay_variable_time: r.channel_stay_variable_time,
            pkg_name: r.pkg_name,
            app_version: r.app_version,
            lib_version: r.lib_version,
            carrier: r.carrier,
            operation_position: ops,
            task_num: r.task_num,
            news_stay_base_duration: r.news_stay_base_duration,
            news_stay_variable_duration: r.news_stay_variable_duration,
            task_interval: 1.0,
            old_share_domain_name: r.old_share_domain_name,
            share_domain_name: r.share_domain_name,
            usage: r.usage,
            out_info_loop_itvl: r.out_info_loop_itvl,
            out_info_refresh_articles_itvl: r.out_info_refresh_articles_itvl,
            out_info_inner_send_itvl: r.out_info_inner_send_itvl,
            operation_distribution: r.operation_distribution
                .split(",")
                .map(|s| s.parse::<f64>().unwrap_or(0.0))
                .collect(),
            void_out_loop_itvl: r.void_out_loop_itvl,
            void_uv_loop_itvl: r.void_uv_loop_itvl,
            void_duration_loop_itvl: r.void_duration_loop_itvl,
            void_default_loop_itvl: r.void_default_loop_itvl,
            reload: false,
            
            trade_no: r.trade_no,
            secret: r.secret,
        };
        
        Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": c
        })))
    }
}
