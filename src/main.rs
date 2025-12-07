mod handlers;
use handlers::*;
mod auth;
use auth::*;
use serde::{
    Serialize,
    Deserialize
};
use std::{
    fs::File,
    io::Read, // read_to_file
    sync::Arc,
};
use axum::{
    Extension,
    middleware,
    routing::{
        Router,
        get,
        post,
    }
};
use redis::{
    AsyncCommands,
    Client,
    Pipeline,
};
use tokio::time::{
    interval,
    Duration,
};
use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about=None)]
struct Cli {
    /// config file
    #[arg(short, long, default_value="./server_config.toml")]
    config: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    port: u32,
    db_path: String,
    expire_time: u64,
    write_back_interval: u64,
    root_account: String,
}

pub fn read_from_toml(f: &str) -> Result<Config, AppError> {
    let mut file = File::open(f)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;
    let config: Config = toml::from_str(&s)?;
    Ok(config)
}

async fn root() -> String {
    "Hello, world".into()
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let cli = Cli::parse();
    let cfg = read_from_toml(&cli.config)?;
    println!("{:?}", &cfg);
    let cfg_arc = Arc::new(cfg);
    let redis_cli_arc= Arc::new(Client::open(
        "redis://127.0.0.1"
    )?);

    // 批量插入到数据库里
    tokio::task::spawn(msg::batch_insert_msgs(
        Arc::clone(&cfg_arc), 
        Arc::clone(&redis_cli_arc)
    ));

    let app = Router::new()
        .route("/", get(root))
        .route("/get_edges_length", get(get_edges_length::GetEdgesLength::handle_get_with_headers))
        .route("/get_edges_info", get(get_edges_info::GetEdgesInfo::handle_get_with_headers_and_redis_cli))
        // .route("/get_edge_config", get(get_edge_config::GetEdgeConfig::handle_get_with_headers_and_redis_cli))
        // .route("/get_edge_config", get(get_edge_config::GetEdgeConfig::handle_get))
        .route("/get_set_configs", get(get_set_configs::GetSetConfigs::handle_get))
        .route("/get_set_config_detail", get(get_set_config_detail::GetSetConfigDetail::handle_get))
        .route("/get_edge_msgs", get(get_edge_msgs::GetEdgeMsgs::handle_get))
        .route("/reload", post(reload::Reload::handle_post_with_redis_cli))
        .route("/start", post(start::Start::handle_post_with_redis_cli))
        .route("/stop", post(stop::Stop::handle_post_with_redis_cli))
        .route("/copy_edge", get(copy_edge::CopyEdge::handle_get))
        .route("/modify_config_items", post(modify_config_items::ModifyConfigItems::handle_post_with_redis_cli))
        // .route("/edge_summary", get(edge_summary::EdgeSummary::handle_get_with_headers_and_redis_cli))
        // auth
        .route_layer(
            middleware::from_fn_with_state(
                Arc::clone(&redis_cli_arc),
                auth_account
            )
        )
        // no auth
        // login应返回sessionid
        .route("/login", post(login::Login::handle_post_with_redis_cli))
        .route("/register", post(register::Register::handle_post_with_header_and_redis_cli))
        .route("/msg", post(msg::Msg::handle_post_with_redis_cli))
        // 主要是为了能让edge也可以获取信息
        .route("/get_edge_config", get(get_edge_config::GetEdgeConfig::handle_get))
        .route("/get_server_edges", get(get_server_edges::GetServerEdegs::handle_get))
        .layer(Extension(Arc::clone(&cfg_arc)))
        .layer(Extension(Arc::clone(&redis_cli_arc)));

    let listener = tokio::net::TcpListener::bind(
        format!("0.0.0.0:{}", &cfg_arc.port)
    ).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
