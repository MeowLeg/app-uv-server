use super::*;


pub struct Msg;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct MsgRequest {
    success: bool,
    func: String,
    edge_code: String,
    data: Option<Value>,
}


impl ExecSql<MsgRequest> for Msg {
    async fn handle_post_with_redis_cli(
            _cfg: Extension<Arc<Config>>,
            rds: Extension<Arc<Client>>,
            prms: Result<Json<MsgRequest>, JsonRejection>
        ) -> Result<Json<Value>, AppError>
    {
        let Json(prms) = prms?;
        let mut rds_cli = rds.get_multiplexed_async_connection().await?;
        let () = rds_cli.rpush("app_uv_msgs", serde_json::to_string_pretty(&prms)?).await?;
        Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": "",
        })))
    }
}


pub async fn batch_insert_msgs(
    cfg: Arc<Config>,
    rds: Arc<Client>,
) -> Result<(), AppError> {
    let mut wb_itvl = interval(Duration::from_secs(cfg.write_back_interval));
    loop {
        wb_itvl.tick().await;

        let mut rds_cli = match rds.get_multiplexed_async_connection().await {
            Ok(r) => r,
            Err(_e) => {
                println!("can not connect redis");
                // break Ok(());
                continue;
            }
        };
        let mut pipe = Pipeline::new();
        pipe.lrange("app_uv_msgs", 0, -1);
        pipe.del("app_uv_msgs");
        // let (msgs, _): (Vec<String>, ()) = pipe.query_async(&mut rds_cli).await?;
        // 防止退出
        let msgs_rslt: Result<(Vec<String>, ()), redis::RedisError> = pipe.query_async(&mut rds_cli).await;
        let msgs = match msgs_rslt {
            Ok((ms, ())) => ms,
            Err(_) => vec![],
        };
        if !msgs.is_empty() {
            let mut conn = SqliteConnection::connect(&cfg.db_path).await?;
            let mut sql = String::from("insert into msg(edge_code, msg) values ");
            let mut prms = vec![];
            for (i, msg) in msgs.iter().enumerate() {
                if i > 0 {
                    sql.push_str(", ");
                }
                if let Ok(struct_msg) = serde_json::from_str::<MsgRequest>(msg) {
                    sql.push_str("(?, ?)");
                    prms.push((
                        struct_msg.edge_code.clone(),
                        match struct_msg.data {
                            Some(d) => serde_json::to_string(&d)?,
                            None => String::from("")
                        }
                    ));
                }
            }
            let mut q = sqlx::query(&sql);
            for msg in prms {
                q = q.bind(msg.0).bind(msg.1);
            }
            q.execute(&mut conn).await?;
        }
    }
}
