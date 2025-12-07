use super::*;

pub struct CopyEdge;
#[derive(Debug, Deserialize)]
pub struct CopyEdgeReq {
    edge_from: String,
    edge_to: String,
}

#[derive(FromRow)]
struct DbId {
    #[sqlx(rename="id")]
    _id: u32
}

impl ExecSql<CopyEdgeReq> for CopyEdge {
    async fn handle_get(
        cfg: Extension<Arc<Config>>,
        prms: Option<Query<CopyEdgeReq>>
    ) -> Result<Json<Value>, AppError> {
        let prms = match prms {
            Some(p) => p,
            None => {
                return Err("no parameter".into());
            }
        };
        let mut conn = SqliteConnection::connect(&cfg.db_path).await?;
        let upt_sql= r#"
            update edge set
                usage = (select usage from edge where code = ?),
                duration_set_id = (select duration_set_id from edge where code = ?),
                out_pv_set_id = (select out_pv_set_id from edge where code = ?)
            where code = ?
        "#;
        let sel_sql = r#"
            select id from app_info where edge_code = ?
        "#;
        let inst_sql = format!(r#"
            insert into app_info(
                app_name, db_path, app_id, mu_jing_id, tide_app_id, svr_url_1, svr_url_2,
                svr_url_out, zs_news_url, channel_id, channel_name, home_page_object_id,
                news_list_len, pkg_name, app_version, lib_version, carrier, old_share_domain_name,
                share_domain_name, operation_distribution, void_out_loop_itvl,
                void_uv_loop_itvl, void_duration_loop_itvl, void_default_loop_itvl, edge_code
            ) select 
                app_name, db_path, app_id, mu_jing_id, tide_app_id, svr_url_1, svr_url_2,
                svr_url_out, zs_news_url, channel_id, channel_name, home_page_object_id,
                news_list_len, pkg_name, app_version, lib_version, carrier, old_share_domain_name,
                share_domain_name, operation_distribution, void_out_loop_itvl,
                void_uv_loop_itvl, void_duration_loop_itvl, void_default_loop_itvl, '{}' as edge_code
            from (select * from app_info where edge_code = ?);
        "#, &prms.edge_to);
        if let Ok(_r) = sqlx::query_as::<Sqlite, DbId>(sel_sql)
            .bind(&prms.edge_to)
            .fetch_one(&mut conn)
            .await {
                return Err("can not copy to edge already existed.".into());
            }

        // let mut tx = conn.begin().await?;
        let _r = sqlx::query(upt_sql)
            .bind(&prms.edge_from)
            .bind(&prms.edge_from)
            .bind(&prms.edge_from)
            .bind(&prms.edge_to)
            // .execute(&mut tx)
            .execute(&mut conn)
            .await?;
        // println!("rows affected is {:?}", r.rows_affected());
        let _r = sqlx::query(&inst_sql)
            .bind(&prms.edge_from)
            // .execute(&mut tx)
            .execute(&mut conn)
            .await?;
        // let rs = tx.commit().await;
        // println!("last row: {:?}", r.last_insert_rowid());
        Ok(Json(json!({
            "success": true, 
            "errMsg": "",
            "data": Value::Null
        })))
    }
}
