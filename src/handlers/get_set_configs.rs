use super::*;

pub struct GetSetConfigs;


#[derive(Debug, Deserialize)]
pub struct GetSetConfigsReq;

#[derive(Debug, Serialize, FromRow)]
pub struct DurationSet {
    id: i32,
    description: String,
    task_num: i32,
    channel_stay_base_time: f32,
    channel_stay_variable_time: f32,
    news_stay_base_duration: f32,
    news_stay_variable_duration: f32
}

#[derive(Debug, Serialize, FromRow)]
pub struct OutPvSet {
    id: i32,
    description: String,
    out_info_loop_itvl: f32
}


impl ExecSql<GetSetConfigsReq> for GetSetConfigs {
    async fn handle_get(
        cfg: Extension<Arc<Config>>,
        _prms: Option<Query<GetSetConfigsReq>>
    ) -> Result<Json<Value>, AppError> {
        let mut conn = SqliteConnection::connect(&cfg.db_path).await?;
        let dur_rs = sqlx::query_as::<Sqlite, DurationSet>(
            "select * from duration_set"
        ).fetch_all(&mut conn).await?;
        let out_rs = sqlx::query_as::<Sqlite, OutPvSet>(
            "select * from out_pv_set"
        ).fetch_all(&mut conn).await?;
        Ok(Json(json!({
            "success": true,
            "errMsg": "set configs got.",
            "data": {
                "duration_sets": dur_rs,
                "out_pv_sets": out_rs
            }
        })))
    }
}
