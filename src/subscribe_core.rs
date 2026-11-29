use crate::config::{Config, Data};
use crate::http_utils;
use crate::utils;
use jiff::Error as JError;
use jiff::civil::DateTime;
use log::{error, info};
use reqwest::Error;
use std::env;
use std::sync::LazyLock;
use std::time::Duration;
use tokio::signal;
use tokio::task::JoinSet;

pub static CONFIG: LazyLock<Config, fn() -> Config> = LazyLock::new(|| Config::read_config());

pub struct SubscribeData {
    pub update_time: DateTime,
    pub chapter_name: String,
}

pub async fn async_run() {
    // test get and send
    if let Ok(g) = env::var("SFTIME_DEBUG") {
        let group: u32 = g.trim().parse().unwrap();
        http_utils::debug(group).await;
        return;
    }

    let subscribe_task = tokio::spawn(subscribe());
    signal::ctrl_c().await.unwrap();
    subscribe_task.abort();
    if let Err(e) = subscribe_task.await {
        if !e.is_cancelled() {
            error!("发生未知错误");
        }
    }
}

async fn subscribe() {
    let books = CONFIG.subscribe.iter();
    let mut join_set = JoinSet::new();
    for (book_id, data) in books {
        join_set.spawn(subscribe_handle(book_id, data));
        tokio::time::sleep(Duration::from_secs(CONFIG.start_interval)).await;
    }

    join_set.join_all().await;
    info!("全部订阅进程结束");
}

async fn subscribe_handle(id: &str, data: &Data) {
    info!("成功订阅: {}", data.book_name);
    let mut latest_time: Option<DateTime> = None;
    let mut need_noice = true;
    loop {
        let subscribe_data = match http_utils::get_subscribe_data(id).await {
            Ok(data) => data,
            Err(e) => {
                if let Some(_) = e.downcast_ref::<JError>() {
                    error!("[{id}] 更新时间解析出现错误, 订阅进程退出");
                } else if let Some(_) = e.downcast_ref::<Error>() {
                    error!("[book_id: {id}] 网络连接出现错误, 订阅进程退出");
                } else {
                    error!("[book_id: {id}] 出现未知错误, 订阅进程退出");
                }
                break;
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
    for group in &data.publish_groups {
        let msg1 = format!("{}更新啦!", data.author);
        let msg2 = format!(
            "《{}》最新章节: {}",
            data.book_name, subscribe_data.chapter_name
        );
        let msg3 = format!(
            "更新时间: {}",
            utils::format_time(subscribe_data.update_time)
        );
        http_utils::send(*group, &msg1).await;
        http_utils::send(*group, &msg2).await;
        http_utils::send(*group, &msg3).await;
    }
}

async fn no_update(data: &Data) {
    for group in &data.noice_groups {
        let msg = format!("坏{}已经超过24小时没更新了", data.author);
        http_utils::send(*group, &msg).await;
    }
}
