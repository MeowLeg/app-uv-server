use super::*;
use super::get_set_configs::{
    DurationSet,
    OutPvSet,
};

pub struct GetSetConfigDetail;


#[derive(Debug, Deserialize)]
pub struct GetSetConfigDetailReq {
    tp: String,
    id: i64,
}


impl ExecSql<GetSetConfigDetailReq> for GetSetConfigDetail {
     async fn handle_get(
        cfg: Extension<Arc<Config>>,
        params: Option<Query<GetSetConfigDetailReq>>
    ) -> Result<Json<Value>, AppError> {
        let prms= match params {
            Some(Query(p)) => p,
            None => {
                return Err("no parameters".into())
            }
        };
        let mut conn = SqliteConnection::connect(&cfg.db_path).await?;
        let data = match prms.tp.as_str() {
            "duration" => {
                let rs = sqlx::query_as::<Sqlite, DurationSet>("select * from duration_set where id = ?")
                    .bind(prms.id)
                    .fetch_all(&mut conn)
                    .await?;
                json!(rs)
            },
            "out_pv" => {
                let rs = sqlx::query_as::<Sqlite, OutPvSet>("select * from out_pv_set where id = ?")
                    .bind(prms.id)
                    .fetch_all(&mut conn)
                    .await?;
                json!(rs)
            },
            _ => {
                Value::Null
            }
        };
        Ok(Json(json!({
            "success": true,
            "errMsg": "config detail got",
            "data": data
        })))
    }
}