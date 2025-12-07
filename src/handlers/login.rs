use super::*;
use uuid::Uuid;

pub struct Login;

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    name: String,
    password: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct LoginResponse {
    pub id: u32,
    pub name: String,
    pub password: String,
    pub email: String,
    pub phone: String,
    pub role: String,
    pub create_time: String,
    pub update_time: String,
    #[sqlx(default)]
    pub session_id: String,
}


impl ExecSql<LoginRequest> for Login {
    async fn handle_post_with_redis_cli(
        cfg: Extension<Arc<Config>>,
        rds: Extension<Arc<Client>>,
        prms: Result<Json<LoginRequest>, JsonRejection>
    ) -> Result<Json<Value>, AppError> {
        let mut conn = SqliteConnection::connect(&cfg.db_path).await?;
        let Json(params) = prms?;
        let sql_sel = r#"
            select * from account where name = ? and password = ?
        "#;
        let mut r = sqlx::query_as::<Sqlite, LoginResponse>(sql_sel)
            .bind(&params.name)
            .bind(md5_encrypt(&params.password))
            .fetch_one(&mut conn)
            .await?;
        let mut rds_con = rds.get_multiplexed_async_connection().await?;
        let u4_str = get_uuid();
        let _: () = rds_con.set(&params.name, &u4_str).await?; // surprise
        r.session_id = u4_str;
        Ok(Json(json!({
            "success": true,
            "errMsg": "account data got",
            "data": r
        })))
    }
}

fn md5_encrypt(pswd: &str) -> String {
    let digest = md5::compute(pswd.as_bytes());
    format!("{digest:x}")
}

fn get_uuid() -> String {
    let u = Uuid::new_v4();
    format!("{u}").split("-").collect::<String>()
}
