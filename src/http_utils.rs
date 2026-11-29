use crate::subscribe_core::SubscribeData;
use reqwest::{Client, Error as RError};
use scraper::selectable::Selectable;
use scraper::{Html, Selector};
use std::sync::LazyLock;
use time::PlainDateTime;
use time::error::Parse;
use time::macros::format_description;
use std::error::Error;

static CLIENT: LazyLock<Client, fn() -> Client> = LazyLock::new(||Client::new());
const UA_KEY: &str = "User-Agent";
const UA_VALUE: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.0.0 Safari/537.36";

pub async fn get_subscribe_data(id: &str) -> Result<SubscribeData, Box<dyn Error>> {
    let html_str = get_html(id).await?;
    parser_data(&html_str)
}

fn parser_data(html_str: &str) -> Result<SubscribeData, Box<dyn Error>> {
    let html = Html::parse_document(&html_str);

    let parser_chapter_title = Selector::parse("h3.chapter-title")?;
    let parser_chapter_name = Selector::parse("a.link")?;
    let chapter_name = html.select(&parser_chapter_title).next().unwrap()
        .select(&parser_chapter_name).next().unwrap().text().next().unwrap();

    let parser_time_select = Selector::parse("div.text-row")?;
    let parser_time2_select = Selector::parse("span.text")?;
    let update_time = html.select(&parser_time_select).nth(1).unwrap()
        .select(&parser_time2_select).next().unwrap().text().next().unwrap().trim();


    let update_time = parser_time(update_time)?;

    Ok(
        SubscribeData {
            update_time,
            chapter_name: String::from(chapter_name)
        }
    )
}

fn parser_time(time: &str) -> Result<PlainDateTime, Parse> {
    let format = format_description!("更新：[year]/[month]/[day] [hour padding:none]:[minute]:[second]");
    PlainDateTime::parse(time, &format)
}


async fn get_html(id: &str) -> Result<String, RError> {
    let url = format!("https://book.sfacg.com/Novel/{}", id);
    CLIENT.get(url).header(UA_KEY, UA_VALUE).send().await?.text().await
}
