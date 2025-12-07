CREATE TABLE IF NOT EXISTS account (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    password TEXT,
    name TEXT,
    email TEXT DEFAULT '',
    phone TEXT DEFAULT '',
    role TEXT DEFAULT 'user',
    create_time TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    update_time TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- INSERT INTO account(name, password, email, phone, role) values('jh', '44c2ccfff57c1265b6c8c954621e2c4a', 'station6945@qq.com', '13857207697', 'admin');
-- INSERT INTO account(name, password, email, phone) values('zsdh', '0e7517141fb53f21ee439b355b5a1d0a', '', '');
-- INSERT INTO edge(code, account_id) values('zscm_20240609_0001', 1);

CREATE TABLE IF NOT EXISTS msg (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    edge_code TEXT DEFAULT '',
    msg TEXT DEFAULT '',
    create_time TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- DROP TABLE edge;
CREATE TABLE IF NOT EXISTS edge (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    server_code TEXT NOT NULL DEFAULT '',
    code TEXT UNIQUE,
    duration_set_id INTEGER DEFAULT 1, -- mut: config
    out_pv_set_id INTEGER DEFAULT 1, -- mut: config
    account_id INTEGER REFERENCES account(id),
    usage TEXT NOT NULL DEFAULT 'duration', -- mut: config
    runnable INTEGER NOT NULL DEFAULT 1, -- mut: start, stop
    trade_no TEXT NOT NULL DEFAULT '',
    secret TEXT NOT NULL DEFAULT '',
    state INTEGER DEFAULT 1,
    create_time TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    update_time TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- update edge set trade_no = 'A673372863063', secret = 'w8cKQRkHlvnItx6b';

-- alter table edge add column trade_no text not NULL DEFAULT '';
-- alter table edge add column secret text not NULL DEFAULT '';

-- INSERT INTO edge(server_code, code) values
--     ('xinlane_0001', 'zscm_20240609_0001'),
--     ('xinlane_0001', 'zscm_20240609_0002'),
--     ('xinlane_0001', 'zscm_20240609_0003'),
--     ('xinlane_0001', 'zscm_20240609_0004'),
--     ('xinlane_0001', 'zscm_20240609_0005'),
--     ('xinlane_0001', 'zscm_20240609_0006'),
--     ('xinlane_0001', 'zscm_20240609_0007'),
--     ('xinlane_0001', 'zscm_20240609_0008'),
--     ('xinlane_0001', 'zscm_20240609_0009'),
--     ('xinlane_0001', 'zscm_20240609_0010'),
--     ('xinlane_0001', 'zscm_20240609_0011'),
--     ('xinlane_0001', 'zscm_20240609_0012');

-- DROP TABLE app_info;
CREATE TABLE IF NOT EXISTS app_info(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    app_name TEXT NOT NULL DEFAULT '',
    db_path TEXT NOT NULL DEFAULT '',
    app_id TEXT NOT NULL DEFAULT '',
    mu_jing_id TEXT NOT NULL DEFAULT '',
    tide_app_id TEXT NOT NULL DEFAULT '',
    svr_url_1 TEXT NOT NULL DEFAULT '',
    svr_url_2 TEXT NOT NULL DEFAULT '',
    svr_url_out TEXT NOT NULL DEFAULT '',
    zs_news_url TEXT NOT NULL DEFAULT '',
    channel_id TEXT NOT NULL DEFAULT '',
    channel_name TEXT NOT NULL DEFAULT '',
    home_page_object_id TEXT NOT NULL DEFAULT '',
    news_list_len INTEGER NOT NULL DEFAULT 0,
    pkg_name TEXT NOT NULL DEFAULT '',
    app_version TEXT NOT NULL DEFAULT '',
    lib_version TEXT NOT NULL DEFAULT '',
    carrier TEXT NOT NULL DEFAULT '',
    old_share_domain_name TEXT NOT NULL DEFAULT '',
    share_domain_name TEXT NOT NULL DEFAULT '',
    operation_distribution TEXT NOT NULL DEFAULT '', --const
    void_out_loop_itvl REAL DEFAULT 5, -- const
    void_uv_loop_itvl REAL DEFAULT 60, -- const
    void_duration_loop_itvl REAL DEFAULT 100, --const
    void_default_loop_itvl REAL DEFAULT 20, -- const
    edge_code TEXT UNIQUE
);

-- INSERT INTO app_info values
--     (1, "竞舟", "../app-uv/appinfo.db", "UMcBDpV4Sk59X43I9eich8", "qek7T5P9cB8IZBV7jrd8MA", "347", "https://bggt.tmuyun.com/iop-ps/sdk/ued", "https://bggt.tmuyun.com/iop-ps/sdk/bt", "https://bggt.tmuyun.com/iop-ps/sdk/data.gif", "https://zsgdlive001_t.wifizs.cn/rust/sobey/releaseNews", "652c1cfd79f6be647c218fc4", "舟山", "15018949", 3, "com.hoge.android.app.zhoushan", "2.23.814", "GSIOP-1.2.5.0,3.2.19.0", "中国电信", "vapp.tmuyun.com", "zhoushan.tidenews.com.cn", "0.1,0.1,0.1,0.2,0.2,0.2,0.5,0.6,0.8,0.8,0.8,0.9,0.9,1.0,1.0,1.0,0.9,0.9,0.9,0.8,0.7,0.7,0.5,0.5", 5.0, 60.0, 100.0, 20.0, 'zscm_20240609_0001'),
--     (2, "竞舟", "../app-uv/appinfo.db", "UMcBDpV4Sk59X43I9eich8", "qek7T5P9cB8IZBV7jrd8MA", "347", "https://bggt.tmuyun.com/iop-ps/sdk/ued", "https://bggt.tmuyun.com/iop-ps/sdk/bt", "https://bggt.tmuyun.com/iop-ps/sdk/data.gif", "https://zsgdlive001_t.wifizs.cn/rust/sobey/releaseNews", "652c1cfd79f6be647c218fc4", "舟山", "15018949", 3, "com.hoge.android.app.zhoushan", "2.23.814", "GSIOP-1.2.5.0,3.2.19.0", "中国电信", "vapp.tmuyun.com", "zhoushan.tidenews.com.cn", "0.1,0.1,0.1,0.2,0.2,0.2,0.5,0.6,0.8,0.8,0.8,0.9,0.9,1.0,1.0,1.0,0.9,0.9,0.9,0.8,0.7,0.7,0.5,0.5", 5.0, 60.0, 100.0, 20.0, 'zscm_20240609_0002'),
--     (3, "竞舟", "../app-uv/appinfo.db", "UMcBDpV4Sk59X43I9eich8", "qek7T5P9cB8IZBV7jrd8MA", "347", "https://bggt.tmuyun.com/iop-ps/sdk/ued", "https://bggt.tmuyun.com/iop-ps/sdk/bt", "https://bggt.tmuyun.com/iop-ps/sdk/data.gif", "https://zsgdlive001_t.wifizs.cn/rust/sobey/releaseNews", "652c1cfd79f6be647c218fc4", "舟山", "15018949", 3, "com.hoge.android.app.zhoushan", "2.23.814", "GSIOP-1.2.5.0,3.2.19.0", "中国电信", "vapp.tmuyun.com", "zhoushan.tidenews.com.cn", "0.1,0.1,0.1,0.2,0.2,0.2,0.5,0.6,0.8,0.8,0.8,0.9,0.9,1.0,1.0,1.0,0.9,0.9,0.9,0.8,0.7,0.7,0.5,0.5", 5.0, 60.0, 100.0, 20.0, 'zscm_20240609_0003'),
--     (4, "竞舟", "../app-uv/appinfo.db", "UMcBDpV4Sk59X43I9eich8", "qek7T5P9cB8IZBV7jrd8MA", "347", "https://bggt.tmuyun.com/iop-ps/sdk/ued", "https://bggt.tmuyun.com/iop-ps/sdk/bt", "https://bggt.tmuyun.com/iop-ps/sdk/data.gif", "https://zsgdlive001_t.wifizs.cn/rust/sobey/releaseNews", "652c1cfd79f6be647c218fc4", "舟山", "15018949", 3, "com.hoge.android.app.zhoushan", "2.23.814", "GSIOP-1.2.5.0,3.2.19.0", "中国电信", "vapp.tmuyun.com", "zhoushan.tidenews.com.cn", "0.1,0.1,0.1,0.2,0.2,0.2,0.5,0.6,0.8,0.8,0.8,0.9,0.9,1.0,1.0,1.0,0.9,0.9,0.9,0.8,0.7,0.7,0.5,0.5", 5.0, 60.0, 100.0, 20.0, 'zscm_20240609_0004');

-- DROP TABLE operation_position;
CREATE TABLE IF NOT EXISTS operation_position (
    id TEXT unique,
    name TEXT NOT NULL DEFAULT '',
    ext TEXT NOT NULL DEFAULT '',
    url TEXT NOT NULL DEFAULT ''
);

-- INSERT INTO operation_position(id, name, ext, url) values
--     ('1182', '0竞舟吃瓜节', '{"op_jump_type":"新闻稿件","op_title":"0竞舟吃瓜节","op_jump_address":"7853486-竞舟商城直播间","op_type":"闪屏","op_location":"-"}', 'https://app.tmuyun.com/webarticle/naturelive2?id=1182&live_show_type=0'),
--     ('13081', '3阅读有礼', '{"op_jump_type":"外链","op_title":"3阅读有礼","op_jump_address":"https:\/\/wifizs.y-h5.iyunxh.com\/module-study\/home\/home?hide_back=1&id=339","op_type":"闪屏","op_location":"-"}', 'https://wifizs.y-h5.iyunxh.com/module-study/home/home?hide_back=1&id=339');

-- DROP TABLE duration_set;
CREATE TABLE IF NOT EXISTS duration_set(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    description TEXT NOT NULL DEFAULT '',
    task_num INTEGER NOT NULL DEFAULT 0,
    channel_stay_base_time REAL NOT NULL DEFAULT 0,
    channel_stay_variable_time REAL NOT NULL DEFAULT 0,
    news_stay_base_duration REAL NOT NULL DEFAULT 0,
    news_stay_variable_duration REAL NOT NULL DEFAULT 0
);

-- INSERT INTO duration_set(description, task_num, channel_stay_base_time, channel_stay_variable_time, news_stay_base_duration, news_stay_variable_duration)
-- VALUES
--     ('1440日活，10分钟平均时长', 10, 90, 5, 55, 5),
--     ('2880日活，10分钟平均时长', 20, 90, 5, 55, 5),
--     ('5760日活，10分钟平均时长', 40, 90, 5, 55, 5),
--     ('1440日活，20分钟平均时长', 20, 240, 5, 55, 5),
--     ('2880日活，20分钟平均时长', 40, 240, 5, 55, 5);

-- drop table out_pv_set;
CREATE TABLE IF NOT EXISTS out_pv_set(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    description TEXT NOT NULL DEFAULT '',
    out_info_loop_itvl REAL NOT NULL DEFAULT 0,
    out_info_refresh_articles_itvl REAL NOT NULL DEFAULT 60,
    out_info_inner_send_itvl REAL NOT NULL DEFAULT 1
);

-- INSERT INTO out_pv_set(description, out_info_loop_itvl)
-- VALUES
--     ('17280次端外日活', 5),
--     ('28800次端外日活', 3),
--     ('86400次端外日活', 1);

-- DROP VIEW edge_info_v;
CREATE VIEW IF NOT EXISTS edge_info_v as
    select
        e.code as code, runnable, usage, trade_no, secret,
        db_path, app_id, mu_jing_id, tide_app_id, svr_url_1, svr_url_2, svr_url_out, zs_news_url, channel_id, channel_name, home_page_object_id, news_list_len, pkg_name, app_version, lib_version, carrier, old_share_domain_name, share_domain_name, operation_distribution, void_out_loop_itvl, void_uv_loop_itvl, void_duration_loop_itvl, void_default_loop_itvl,
        task_num, channel_stay_base_time, channel_stay_variable_time, news_stay_base_duration, news_stay_variable_duration,
        out_info_loop_itvl,out_info_refresh_articles_itvl, out_info_inner_send_itvl 
    from edge e, app_info ai
    left join duration_set ds
        on ds.id = e.duration_set_id
    left join out_pv_set ops
        on ops.id = e.out_pv_set_id
    where e.code = ai.edge_code;

-- TEST
-- INSERT INTO app_info(app_name, db_path, app_id, mu_jing_id, tide_app_id, edge_code) 
--     select app_name, db_path, app_id, mu_jing_id, tide_app_id, 'zscm_20240609_0005' from (select * from app_info where id = 1);

-- 不支持
-- update edge t1
-- join edge t2
-- on t2.code = 'zscm_20240609_0001'
-- set t1.duration_set_id = t2.duration_set_id,
--     t1.out_pv_set_id = t2.out_pv_set_id
-- where t1.code = 'zscm_20240609_0005';

