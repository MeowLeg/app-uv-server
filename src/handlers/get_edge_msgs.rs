use super::*;


pub struct GetEdgeMsgs;

#[derive(Debug, Deserialize, Default)]
pub struct GetEdgeMsgsRequest {
    code: String,
    #[serde(rename="lastFetchId", default)]
    last_fetch_id: u64,
    #[serde(default)]
    num: i64
}

#[derive(Debug, Serialize, FromRow)]
struct Msg {
    id: u32,
    edge_code: String,
    msg: Value,
    create_time: String,
}


impl ExecSql<GetEdgeMsgsRequest> for GetEdgeMsgs {
    async fn handle_get(
        cfg: Extension<Arc<Config>>,
        prms: Option<Query<GetEdgeMsgsRequest>>
    ) -> Result<Json<Value>, AppError> {
        let mut prms = match prms {
            Some(Query(inner)) => inner,
            None => return Err("no parameter".into())
        };
        if prms.code.is_empty() {
            return Err("no code parameter".into())
        }
        if prms.num == 0 || prms.num > 10 {
            prms.num = 10;
        }
        // println!("last fetch row id is {}", prms.last_fetch_id);
        let sql = if prms.last_fetch_id == 0 {
            format!("select id, edge_code, json(msg) as msg, json_extract(msg, '$.time') as create_time from msg where edge_code = ? order by id desc limit {}", prms.num)
        } else {
            format!(
                "select id, edge_code, json(msg) as msg,  json_extract(msg, '$.time') as create_time from msg where id > {} and edge_code = ? limit {}",
                &prms.last_fetch_id,
                prms.num
            )
        };
        let mut conn = SqliteConnection::connect(&cfg.db_path).await?;
        let mut rs = sqlx::query_as::<Sqlite, Msg>(&sql)
            .bind(&prms.code)
            .fetch_all(&mut conn)
            .await?;
        if prms.last_fetch_id == 0 {
            rs.reverse();
        }

        Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": rs
        })))
    }
}
