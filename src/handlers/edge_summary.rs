#![allow(dead_code)]

use super::*;
use chrono::Local;
use std::collections::HashMap;

pub struct EdgeSummary;

#[derive(Debug, Deserialize)]
pub struct EdgeSummaryReq {
    code: String,
    date: Option<String>
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
struct Summary {
    tp: String,
    cnt: u32,
}

fn today_str() -> String {
    let n = Local::now();
    n.format("%Y-%m-%d").to_string()
}

impl ExecSql<EdgeSummaryReq> for EdgeSummary {
    async fn handle_get_with_headers_and_redis_cli(
        _headers: http::HeaderMap,
        cfg: Extension<Arc<Config>>,
        rds: Extension<Arc<Client>>,
        prms: Option<Query<EdgeSummaryReq>>
    ) -> Result<Json<Value>, AppError> {
        let prms = match prms {
            Some(Query(p)) => p,
            None => {
                return Err("no parameter".into());
            }
        };
        let date = match prms.date {
            Some(d) => d,
            None => today_str()
        };
        let mut rds_conn = rds.get_multiplexed_async_connection().await?;
        let rds_key = format!("app_uv_edge_summary_{}", &prms.code);
        let rs = match rds_conn.get::<_, String>(&rds_key).await {
            Ok(s) => serde_json::from_str(&s)?,
            Err(_) => {
                let rs_ = _read_from_db(&cfg.db_path, &prms.code, &date).await?;
                let s = serde_json::to_string_pretty(&rs_)?;
                let _ = rds_conn.set_ex::<_, String, String>(rds_key, s, 60).await?;
                rs_
            }
        };
        Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": rs
        })))
    }

}

async fn _read_from_db(db_path: &str, code: &str, date: &str) -> Result<HashMap<String, u32>, AppError> {
    let mut conn = SqliteConnection::connect(db_path).await?;
    let sql = r#"
        select count(*) as cnt, json_extract(msg, '$.name') as tp from msg 
        where edge_code = ? and substr(create_time, 1, 10) == ? and tp != ''
        group by tp
    "#;
    let rs = sqlx::query_as::<Sqlite, Summary>(sql)
        .bind(code)
        .bind(date)
        .fetch_all(&mut conn)
        .await?;
    let mut h = HashMap::new();
    for r in rs.into_iter() {
        h.insert(r.tp, r.cnt);
    }

    Ok(h)
}