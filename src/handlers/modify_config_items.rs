use super::*;


pub struct ModifyConfigItems;


#[derive(Debug, Deserialize)]
pub struct ModifyConfigItemsRequest{
    edge_code: String,
    config_items: Vec<ItemPair>,
    duration_set_id: u32,
    out_pv_set_id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct ItemPair {
    key: String,
    value: String,
    tbl: String,
}

impl ExecSql<ModifyConfigItemsRequest> for ModifyConfigItems{
    async  fn handle_post_with_redis_cli(
        cfg: Extension<Arc<Config>>,
        rds: Extension<Arc<Client>>,
        params: Result<Json<ModifyConfigItemsRequest>, JsonRejection>
    ) -> Result<Json<Value>, AppError> {
        let Json(prms) = params?;
        let mut conn = SqliteConnection::connect(&cfg.db_path).await?;
        let _ = sqlx::query(
            "update edge set duration_set_id = ?, out_pv_set_id = ? where code = ?"
        )
            .bind(prms.duration_set_id)
            .bind(prms.out_pv_set_id)
            .bind(&prms.edge_code)
            .execute(&mut conn)
            .await?;
        let mut tx = conn.begin().await?;
        for i_p in prms.config_items.iter() {
            if i_p.tbl.is_empty() {
                continue;
            }
            let cond_name = if &i_p.tbl == "app_info" {
                "edge_code"
            } else {
                "code"
            };
            let _ = sqlx::query(
                &format!("update {} set {} = ? where {} = ?", i_p.tbl, i_p.key, cond_name)
            )
                .bind(&i_p.value)
                .bind(&prms.edge_code)
                .execute(&mut tx)
                .await;
        }
        let _rslt = tx.commit().await;
        let mut cli = rds.get_multiplexed_async_connection().await?;
        let ip: String = cli.get(format!(
            "app_uv_edge_ip_{}", prms.edge_code
        )).await?;
        Ok(Json(post_data(
            &format!("http://{ip}/modify_config_items"), 
            json!(prms.config_items)
        ).await?))
    }
}
