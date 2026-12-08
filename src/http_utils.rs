use crate::config::Platform;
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

pub async fn get_subscribe_data(
    id: &str,
    platform: &Platform,
) -> Result<SubscribeData, ParserError> {
    let html_str = get_html(id, platform).await?;
    match platform {
        Platform::SFACG => parser_sfacg_data(&html_str),
        Platform::TOMATO => parser_tomato_data(&html_str),
    }
}

fn parser_sfacg_data(html_str: &str) -> Result<SubscribeData, ParserError> {
    let html = Html::parse_document(&html_str);

    let parser_chapter_title = Selector::parse("h3.chapter-title")?;
    let parser_chapter_name = Selector::parse("a.link")?;
    let chapter_name = html
        .select(&parser_chapter_title)
        .next()
        .ok_or(ParserError::NoneError)?
        .select(&parser_chapter_name)
        .next()
        .ok_or(ParserError::NoneError)?
        .text()
        .next()
        .ok_or(ParserError::NoneError)?
        .trim();

    let parser_time_select = Selector::parse("div.text-row")?;
    let parser_time2_select = Selector::parse("span.text")?;
    let update_time = html
        .select(&parser_time_select)
        .nth(1)
        .ok_or(ParserError::NoneError)?
        .select(&parser_time2_select)
        .next()
        .ok_or(ParserError::NoneError)?
        .text()
        .next()
        .ok_or(ParserError::NoneError)?
        .trim();

    let update_time = utils::parser_sfacg_time(update_time)?;

    Ok(SubscribeData {
        update_time,
        chapter_name: chapter_name.to_string(),
    })
}

fn parser_tomato_data(html_str: &str) -> Result<SubscribeData, ParserError> {
    let html = Html::parse_document(html_str);
    let parser_chapter_title = Selector::parse("span.info-last-title")?;
    let chapter_name = html
        .select(&parser_chapter_title)
        .next()
        .ok_or(ParserError::NoneError)?
        .text()
        .nth(1)
        .ok_or(ParserError::NoneError)?
        .trim();

    let parser_time_select = Selector::parse("span.info-last-time")?;
    let update_time = html
        .select(&parser_time_select)
        .next()
        .ok_or(ParserError::NoneError)?
        .text()
        .next()
        .ok_or(ParserError::NoneError)?
        .trim();

    let update_time = utils::parser_tomato_time(update_time)?;

    Ok(SubscribeData {
        update_time,
        chapter_name: chapter_name.to_string(),
    })
}

async fn get_html(id: &str, platform: &Platform) -> Result<String, RError> {
    let url = match platform {
        Platform::SFACG => format!("https://book.sfacg.com/Novel/{}", id),
        Platform::TOMATO => format!("https://fanqienovel.com/page/{}", id),
    };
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

#[cfg(test)]
mod test {
    use super::*;

    #[tokio::test]
    async fn test_sfacg() {
        let id = "730611";
        let platform = Platform::SFACG;
        let html_str = get_html(id, &platform).await.unwrap();
        let data = parser_sfacg_data(&html_str).unwrap();
        println!("{} {}", data.chapter_name, data.update_time)
    }

    #[tokio::test]
    async fn test_tomato() {
        let id = "7573446388428573720";
        let platform = Platform::TOMATO;
        let html_str = get_html(id, &platform).await.unwrap();
        let data = parser_tomato_data(&html_str).unwrap();
        println!("{} {}", data.chapter_name, data.update_time)
    }
}
