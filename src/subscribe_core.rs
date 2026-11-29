use crate::config::Config;
use std::sync::LazyLock;
use std::time::Duration;
use log::error;
use time::PrimitiveDateTime;
use tokio::signal;
use tokio::task::JoinSet;

pub static CONFIG: LazyLock<Config, fn() -> Config> = LazyLock::new(|| Config::read_config());

pub struct SubscribeData {
    pub update_time: PrimitiveDateTime,
    pub chapter_name: String
}

pub async fn async_run() {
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
        join_set.spawn(subscribe_handle());
        tokio::time::sleep(Duration::from_secs(CONFIG.start_interval)).await;
    }

    join_set.join_all().await;
}

async fn subscribe_handle() {
    // todo
}

