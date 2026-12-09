use crate::config::{Config, Data};
use crate::error::ParserError;
use crate::http_utils;
use crate::utils;
use jiff::civil::DateTime;
use log::{error, info, warn};
use std::env;
use std::io;
use std::string::String;
use std::sync::LazyLock;
use std::thread;
use std::time::Duration;
use tokio::select;
use tokio::sync::mpsc;
use tokio::task::JoinSet;

pub static CONFIG: LazyLock<Config, fn() -> Config> = LazyLock::new(|| Config::read_config());

pub struct SubscribeData {
    pub update_time: DateTime,
    pub chapter_name: String,
}

pub async fn async_run() {
    if let Ok(g) = env::var("SFTIME_DEBUG") {
        let group: u32 = g.trim().parse().unwrap();
        debug(group).await;
        return;
    }

    let (tx, mut rx) = mpsc::unbounded_channel();
    thread::spawn(move || {
        loop {
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            match input.as_str().trim() {
                "stop" => {
                    tx.send("stop".to_string()).unwrap();
                    break;
                }
                _ => error!("未知指令"),
            }
        }
    });
    let process_input_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            match msg.as_str() {
                "stop" => break,
                _ => error!("未知指令"),
            }
        }
    });
    let subscribe_task = tokio::spawn(subscribe());
    select! {
        _ = process_input_task => info!("bye~"),
        _ = subscribe_task => info!("全部订阅进程结束")
    }
}

async fn subscribe() {
    let books = CONFIG.subscribe.iter();
    let mut join_set = JoinSet::new();
    for data in books {
        join_set.spawn(subscribe_handle(data));
        tokio::time::sleep(Duration::from_secs(CONFIG.start_interval)).await;
    }

    join_set.join_all().await;
}

async fn subscribe_handle(data: &Data) {
    info!("成功订阅: {}", data.book_name);
    let id = &data.id;
    let platform = &data.platform;
    let mut latest_time: Option<DateTime> = None;
    let mut need_noice = true;
    let mut failed_count = 0;
    loop {
        let subscribe_data = match http_utils::get_subscribe_data(id, platform).await {
            Ok(data) => {
                failed_count = 0;
                data
            }
            Err(e) => {
                log_error(e, &data.book_name);
                failed_count += 1;
                if failed_count > CONFIG.failed_try {
                    error!("[{}] 已达最大重试次数, 订阅进程退出", id);
                    break;
                } else {
                    warn!("[{}] 重试次数 {}/{}", id, failed_count, CONFIG.failed_try);
                    tokio::time::sleep(Duration::from_secs(CONFIG.search_interval)).await;
                    continue;
                }
            }
        };
        let update_time = subscribe_data.update_time;
        if need_noice && utils::get_diff_min(utils::get_now() - update_time) >= 60 * 24 + 30 {
            need_noice = false;
            no_update(&data).await;
        }
        if let Some(latest_data) = latest_time {
            if latest_data != update_time {
                info!("发现《{}》更新!", data.book_name);
                need_noice = true;
                on_update(data, &subscribe_data).await;
            }
        };
        latest_time = Some(update_time);
        tokio::time::sleep(Duration::from_secs(CONFIG.search_interval)).await;
    }
}

async fn on_update(data: &Data, subscribe_data: &SubscribeData) {
    let msg = format!(
        "{}更新啦!\n\
        《{}》\n\
        最新章节:\n\
        {}\n\
        更新时间: {}",
        data.author,
        data.book_name,
        subscribe_data.chapter_name,
        utils::format_time(subscribe_data.update_time)
    );
    for group in &data.publish_groups {
        http_utils::send(*group, &msg).await;
    }
}

async fn no_update(data: &Data) {
    let msg = format!("坏{}已经超过24小时没更新了", data.author);
    for group in &data.noice_groups {
        http_utils::send(*group, &msg).await;
    }
}

fn log_error(e: ParserError, name: &str) {
    match e {
        ParserError::NetworkError => error!("《{}》出现网络错误", name),
        ParserError::ParserTimeError => error!("《{}》出现时间解析错误", name),
        ParserError::SelectorError | ParserError::NoneError => {
            error!("《{}》出现网页解析错误", name)
        }
    }
}

async fn debug(group: u32) {
    for data in &CONFIG.subscribe {
        let subscribe_data = match http_utils::get_subscribe_data(&data.id, &data.platform).await {
            Ok(data) => data,
            Err(e) => {
                log_error(e, &data.book_name);
                continue;
            }
        };
        let msg = format!(
            "《{}》\n\
            最新章节:\n\
            {}\n\
            更新时间: {}",
            &data.book_name,
            subscribe_data.chapter_name,
            utils::format_time(subscribe_data.update_time)
        );
        http_utils::send(group, &msg).await;
    }
}
