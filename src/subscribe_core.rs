use crate::config::{Config, Data};
use crate::error::ParserError;
use crate::http_utils;
use crate::utils;
use jiff::civil::DateTime;
use log::{error, info, warn};
use rand;
use std::env;
use std::io;
use std::string::String;
use std::sync::LazyLock;
use std::thread;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::task::JoinSet;

pub static CONFIG: LazyLock<Config, fn() -> Config> = LazyLock::new(|| Config::read_config());

pub struct SubscribeData {
    pub update_time: DateTime,
    pub chapter_name: String,
}

pub async fn run() {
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

    let mut join_set = JoinSet::new();
    join_set.spawn(async move {
        while let Some(msg) = rx.recv().await {
            match msg.as_str() {
                "stop" => break,
                _ => error!("未知指令"),
            }
        }
    });
    join_set.spawn(run_subscriptions());

    if let Some(result) = join_set.join_next().await {
        result.unwrap_or_else(|_| error!("任务出现异常"));
    }
    join_set.shutdown().await;
    info!("bye~")
}

async fn run_subscriptions() {
    let books = CONFIG.subscribe.iter();
    let mut join_set = JoinSet::new();
    let mut count: usize = 0;
    for data in books {
        join_set.spawn(book_loop(data));
        count += 1;
        if count < CONFIG.subscribe.len() {
            let wait = CONFIG.start_interval_secs + rand::random_range(0..=CONFIG.jitter_secs);
            tokio::time::sleep(Duration::from_secs(wait)).await;
        }
    }

    join_set.join_all().await;
    info!("全部订阅进程已结束");
}

async fn book_loop(data: &Data) {
    info!("成功订阅: {}", data.book_name);
    let mut latest_time: Option<DateTime> = None;
    let mut need_notice = true;
    loop {
        let subscribe_data = match fetch_with_retry(data).await {
            Ok(data) => data,
            Err(_) => break,
        };
        let update_time = subscribe_data.update_time;
        if need_notice && utils::get_diff_min(utils::get_now() - update_time) >= 60 * 24 + 30 {
            need_notice = false;
            no_update(&data).await;
        }
        if let Some(latest_data) = latest_time {
            if latest_data != update_time {
                info!("发现《{}》更新!", data.book_name);
                need_notice = true;
                on_update(data, &subscribe_data).await;
            }
        };
        latest_time = Some(update_time);
        wait_normal().await;
    }
}

async fn fetch_with_retry(data: &Data) -> Result<SubscribeData, ()> {
    let mut failed_tries = 0;
    let mut suspend_rounds = 0;
    loop {
        match http_utils::get_subscribe_data(&data.id, &data.platform).await {
            Ok(subscribe_data) => {
                if failed_tries != 0 || suspend_rounds != 0 {
                    info!("《{}》重试成功~", &data.book_name)
                }
                return Ok(subscribe_data);
            }
            Err(e) => {
                log_error(e, &data.book_name);
                if suspend_rounds >= CONFIG.max_suspend_rounds {
                    error!("《{}》已达最大挂起次数, 订阅进程退出", &data.book_name);
                    return Err(());
                } else if failed_tries >= CONFIG.max_failed_tries {
                    warn!(
                        "《{}》因解析错误次数过多已挂起, 疑似受到速率限制, 将于{}s后重试",
                        &data.book_name, CONFIG.suspend_duration_secs
                    );
                    failed_tries = 0;
                    suspend_rounds += 1;
                    wait_suspend().await;
                } else {
                    failed_tries += 1;
                    warn!(
                        "《{}》出现解析错误, 将于约{}s后尝试重新获取({}/{})",
                        &data.book_name,
                        CONFIG.search_interval_secs,
                        failed_tries,
                        CONFIG.max_failed_tries
                    );
                    wait_normal().await;
                }
            }
        }
        info!("《{}》开始重试", &data.book_name)
    }
}

async fn wait_normal() {
    let wait = CONFIG.search_interval_secs + rand::random_range(0..=CONFIG.jitter_secs);
    tokio::time::sleep(Duration::from_secs(wait)).await;
}

async fn wait_suspend() {
    tokio::time::sleep(Duration::from_secs(CONFIG.suspend_duration_secs)).await;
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
    send_groups(msg, &data.publish_groups).await;
}

async fn no_update(data: &Data) {
    let msg = format!("坏{}已经超过24小时没更新了", data.author);
    send_groups(msg, &data.notice_groups).await;
}

async fn send_groups(msg: String, groups: &Vec<u32>) {
    let mut join_set = JoinSet::new();
    for group in groups {
        let group = *group;
        let msg = msg.clone();
        join_set.spawn(async move {
            http_utils::send(group, msg.as_str()).await;
        });
    }
    join_set.join_all().await;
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
