use super::*;


pub struct GetServerEdegs;


#[derive(Debug, Deserialize)]
pub struct GetServerEdegsReq {
    code: String
}

#[derive(Debug, Serialize, FromRow)]
struct Edge {
    server_code: String,
    code: String,
    duration_set_id: u32,
    out_pv_set_id: u32
}

impl ExecSql<GetServerEdegsReq> for GetServerEdegs {
    async fn handle_get(
        cfg: Extension<Arc<Config>>,
        prms: Option<Query<GetServerEdegsReq>>
    ) -> Result<Json<Value>, AppError> {
        let prms = match prms {
            Some(Query(p)) => p,
            None => {
                return Err("no parameter.".into());
            }
        };
        let mut conn = sqlx::SqliteConnection::connect(&cfg.db_path).await?;
        let rs = sqlx::query_as::<Sqlite, Edge>(
            "select * from edge where server_code = ?"
        )
            .bind(&prms.code)
            .fetch_all(&mut conn)
            .await
            .unwrap_or_default();
        
        Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": rs
        })))
    }
}
