use super::*;
use sqlx::sqlite::Sqlite;
use chrono::Local;
use std::collections::HashMap;


pub struct GetEdgesInfo;

#[derive(Debug, Deserialize, Default)]
pub struct GetEdgesInfoReq {
    #[serde(default)]
    page: i32,
    #[serde(rename="pageSize", default)]
    page_size: i32,
}

#[derive(Debug, FromRow)]
struct EdgeCode {
    app_name: String,
    server_code: String,
    usage: String,
    code: String,
    duration_set_id: u32,
    out_pv_set_id: u32,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
struct EdgeSummary {
    edge_code: String,
    cnt: u32,
    tp: String,
}

#[derive(Debug, Serialize)]
pub struct EdgeInfo {
    app_name: String,
    server_code: String,
    usage: String,
    code: String,
    ip: String,
    port: String,
    duration_set_id: u32,
    out_pv_set_id: u32,
    runnable: bool,
    summary: HashMap<String, u32>
}

fn _today_str() -> String {
    let n = Local::now();
    n.format("%Y-%m-%d").to_string()
}

impl ExecSql<GetEdgesInfoReq> for GetEdgesInfo {
    async fn handle_get_with_headers_and_redis_cli(
        headers: http::HeaderMap,
        cfg: Extension<Arc<Config>>,
        rds: Extension<Arc<Client>>,
        params: Option<Query<GetEdgesInfoReq>>
    ) -> Result<Json<Value>, AppError> {
        let account = match headers.get("account") {
            Some(ant) => ant.to_str()?,
            None => ""
        };
        if account.is_empty() {
            return Err("no account".into());
        }
        let mut params = params.unwrap_or_default();
        if params.page_size == 0 {
            params.page_size = 10;
        }
        if params.page == 0 {
            params.page = 1;
        }
        let mut conn = SqliteConnection::connect(&cfg.db_path).await?;
        let sql = if account == cfg.root_account {
            format!(r#"
                select
                    usage, server_code, code, duration_set_id,
                    out_pv_set_id, ifnull(app_name, '') as app_name
                from edge
                    left join app_info on app_info.edge_code = edge.code
                where state = 1
                order by edge.id
                limit {} offset {}
            "#, params.page_size, (params.page - 1) * params.page_size
            )
        } else {
            format!(r#"
                select
                    usage, server_code, code, duration_set_id,
                    out_pv_set_id, ifnull(app_name, '') as app_name
                from edge
                    left join app_info on app_info.edge_code = edge.code
                where state = 1 and account_id in
                    (select id from account where name = '{}')
                order by edge.id
                limit {} offset {}
            "#, &account, params.page_size, (params.page - 1) * params.page_size)
        };
        let mut eis: Vec<EdgeInfo> = vec![];
        let mut con = rds.get_multiplexed_async_connection().await?;
        let rs = sqlx::query_as::<Sqlite, EdgeCode>(&sql)
            .fetch_all(&mut conn)
            .await?;
        // println!("rs is {:?}", &rs);
        let sql_cnt = r#"
            select
                edge.id, 
                count(*) as cnt, json_extract(msg, '$.name') as tp, edge_code,
                json_extract(msg, '$.num') as num 
            from edge
            left join msg on msg.edge_code = edge.code and 
                substr(msg.create_time, 1, 10) == ? and tp != '' and num != 0
            group by edge_code, tp
        "#;
        let rds_key = "app_uv_edge_summary";
        // let rs_cnt = sqlx::query_as::<Sqlite, EdgeSummary>(&sql_cnt)
        //     .bind(_today_str())
        //     .fetch_all(&mut conn)
        //     .await?;
        let rs_cnt: Vec<EdgeSummary> = match con.get::<_, String>(&rds_key).await {
            Ok(s) => serde_json::from_str(&s)?,
            Err(_) => {
                let rs_= sqlx::query_as::<Sqlite, EdgeSummary>(sql_cnt)
                    .bind(_today_str())
                    .fetch_all(&mut conn)
                    .await?;
                let s = serde_json::to_string_pretty(&rs_)?;
                let _ = con.set_ex::<_, String, String>(rds_key, s, 60).await?;
                rs_
            }
        };
        // println!("rs_cnt is {:?}", &rs_cnt);
        for r in rs.into_iter() {
            let ip: String = match con.get(
                format!("app_uv_edge_ip_{}", &r.code)
            ).await {
                Ok(ip) => ip,
                Err(_) => "".into(),
            };
            let cfg_str: String = match con.get(
                format!("app_uv_edge_config_{}", &r.code)
            ).await {
                Ok(cfg_str)=> cfg_str,
                Err(_) => "".into()
            };
            let runnable = match serde_json::from_str::<Value>(&cfg_str) {
                Ok(v) => {
                    v["runnable"].as_bool().unwrap_or(false)
                },
                Err(_) => false
            };
            let mut h = HashMap::<String, u32>::new();
            for rc in rs_cnt.iter() {
                if rc.edge_code == r.code {
                    h.insert(rc.tp.clone(), rc.cnt);
                }
            }
            if !h.contains_key("duration") {
                h.insert("duration".into(), 0);
            }
            if !h.contains_key("out_pv") {
                h.insert("out_pv".into(), 0);
            }
            if ip.is_empty() {
                eis.push(EdgeInfo {
                    app_name: r.app_name,
                    usage: r.usage,
                    server_code: r.server_code,
                    code: r.code,
                    duration_set_id: r.duration_set_id,
                    out_pv_set_id: r.out_pv_set_id,
                    ip: "".into(),
                    port: "".into(),
                    runnable,
                    summary: h,
                });
            } else {
                let ip_eles: Vec<&str> = ip.split(":").collect();
                eis.push(EdgeInfo {
                    app_name: r.app_name,
                    usage: r.usage,
                    server_code: r.server_code,
                    code: r.code,
                    duration_set_id: r.duration_set_id,
                    out_pv_set_id: r.out_pv_set_id,
                    ip: ip_eles[0].into(),
                    port: ip_eles[1].into(),
                    runnable,
                    summary: h,
                });
            }
        }

        Ok(Json(json!({
            "success": true,
            "errMsg": "edges info get success",
            "data": eis,
        })))
    }
}
