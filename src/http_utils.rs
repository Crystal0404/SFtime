use crate::error::ParserError;
use crate::subscribe_core::CONFIG;
use crate::subscribe_core::SubscribeData;
use crate::utils;
use log::error;
use reqwest::header::HeaderMap;
use reqwest::{Client, Error as RError};
use scraper::selectable::Selectable;
use scraper::{Html, Selector};
use serde_json::json;
use std::sync::LazyLock;

static CLIENT: LazyLock<Client, fn() -> Client> = LazyLock::new(|| Client::new());
const UA_KEY: &str = "User-Agent";
const UA_VALUE: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.0.0 Safari/537.36";

pub async fn get_subscribe_data(id: &str) -> Result<SubscribeData, ParserError> {
    let html_str = get_html(id).await?;
    parser_data(&html_str)
}

fn parser_data(html_str: &str) -> Result<SubscribeData, ParserError> {
    let html = Html::parse_document(&html_str);

    let parser_chapter_title = Selector::parse("h3.chapter-title")?;
    let parser_chapter_name = Selector::parse("a.link")?;
    let chapter_name = html
        .select(&parser_chapter_title)
        .next()
        .unwrap()
        .select(&parser_chapter_name)
        .next()
        .unwrap()
        .text()
        .next()
        .unwrap();

    let parser_time_select = Selector::parse("div.text-row")?;
    let parser_time2_select = Selector::parse("span.text")?;
    let update_time = html
        .select(&parser_time_select)
        .nth(1)
        .unwrap()
        .select(&parser_time2_select)
        .next()
        .unwrap()
        .text()
        .next()
        .unwrap()
        .trim();

    let update_time = utils::parser_time(update_time)?;

    Ok(SubscribeData {
        update_time,
        chapter_name: String::from(chapter_name),
    })
}

async fn get_html(id: &str) -> Result<String, RError> {
    let url = format!("https://book.sfacg.com/Novel/{}", id);
    CLIENT
        .get(url)
        .header(UA_KEY, UA_VALUE)
        .send()
        .await?
        .text()
        .await
}

pub async fn send(group_id: u32, msg: &str) {
    let url = format!("http://127.0.0.1:{}/api/send_group_message", CONFIG.port);
    let mut headers = HeaderMap::new();
    headers.insert("Content-Type", "application/json".parse().unwrap());
    headers.insert(
        "Authorization",
        format!("Bearer {}", CONFIG.token).parse().unwrap(),
    );
    let data = json!({
        "group_id": group_id,
        "message": [
            {
                "type": "text",
                "data": {
                    "text": msg
                }
            }
        ]
    });
    match CLIENT.post(url).headers(headers).json(&data).send().await {
        Ok(response) => match response.status().as_u16() {
            200 => {}
            401 => error!("推送鉴权失败"),
            _ => error!("推送出现未知错误"),
        },
        Err(_) => {
            error!("消息发送出现未知异常:(");
        }
    }
}

pub async fn debug(group: u32) {
    let data = get_subscribe_data("540307").await.unwrap();
    let diff = utils::get_diff_min(utils::get_now() - data.update_time);
    let msg1 = format!("最新章节: {}", &data.chapter_name);
    let msg2 = format!("更新时间: {}", utils::format_time(data.update_time));
    let msg3 = format!("上次更新已经过去了{:?}min", diff);
    send(group, &msg1).await;
    send(group, &msg2).await;
    send(group, &msg3).await;
}

#[cfg(test)]
mod test {
    use super::*;
    use std::env;

    #[tokio::test]
    async fn test() {
        let group: u32 = env::var("SFTIME_GROUP")
            .expect("need GROUP var!")
            .trim()
            .parse()
            .unwrap();
        debug(group).await;
    }

    #[test]
    fn parse_time_test() {
        let s1 = "更新：2026/12/1 0:30:02";
        let s2 = "更新：2026/12/21 12:30:02";
        utils::parser_time(s1).expect(&format!("{} 解析失败", s1));
        utils::parser_time(s1).expect(&format!("{} 解析失败", s2));
    }
}
