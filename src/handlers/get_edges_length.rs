use super::*;

pub struct GetEdgesLength;

#[derive(Debug, Deserialize)]
pub struct GetEdgesLengthRequest;

#[derive(Debug, FromRow)]
struct EdgeNum {
    num: i64,
}

#[derive(Debug, FromRow)]
struct AccountRole {
    id: i64,
    role: String
}


impl ExecSql<GetEdgesLengthRequest> for GetEdgesLength {
    async  fn handle_get_with_headers(
        headers: http::HeaderMap,
        cfg: Extension<Arc<Config>>,
        _params: Option<Query<GetEdgesLengthRequest>>
    ) -> Result<Json<Value>, AppError> {
        let account = match headers.get("account") {
            Some(ant) => ant.to_str()?,
            None => ""
        };
        if account.is_empty() {
            return Err("no account".into());
        }
        let mut conn = SqliteConnection::connect(&cfg.db_path).await?;
        let role_sql = "select id, role from account where name = ?";
        let r = sqlx::query_as::<Sqlite, AccountRole>(role_sql)
            .bind(account)
            .fetch_one(&mut conn)
            .await?;
        let sql = if r.role == "admin" {
            "select count(*) as num from edge where state = 1".into()
        } else {
            format!("select cuont(*) as num from edge where state = 1 and account_id = {}", r.id)
        };
        let r = sqlx::query_as::<Sqlite, EdgeNum>(&sql)
            .fetch_one(&mut conn)
            .await?;
        Ok(Json(json!({
            "success": true,
            "errMsg": "",
            "data": r.num,
        })))
    }
}
