use crate::subscribe_core::CONFIG;
use reqwest::Client;
use reqwest::header::HeaderMap;
use std::sync::LazyLock;

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36";
pub static TOMATO_CLIENT: LazyLock<Client, fn() -> Client> = LazyLock::new(|| {
    // 番茄比较敏感
    let mut header = HeaderMap::new();
    header.insert("accept", "text/html,application/xhtml+xml,application/xml;q=0.9,image/jxl,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7".parse().unwrap());
    header.insert("accept-language", "zh-CN,zh;q=0.9".parse().unwrap());
    header.insert("cache-control", "max-age=0".parse().unwrap());
    header.insert("priority", "u=0, i".parse().unwrap());
    header.insert("referer", "https://fanqienovel.com/".parse().unwrap());
    header.insert(
        "sec-ch-ua",
        r#""Chromium";v="158", "Not.A/Brand";v="24", "Google Chrome";v="158""#
            .parse()
            .unwrap(),
    );
    header.insert("sec-ch-ua-mobile", "?0".parse().unwrap());
    header.insert("sec-ch-ua-platform", r#""Windows""#.parse().unwrap());
    header.insert("sec-fetch-dest", "document".parse().unwrap());
    header.insert("sec-fetch-mode", "navigate".parse().unwrap());
    header.insert("sec-fetch-user", "?1".parse().unwrap());
    header.insert("upgrade-insecure-requests", "1".parse().unwrap());
    Client::builder()
        .user_agent(UA)
        .default_headers(header)
        .build()
        .unwrap()
});

pub static SF_CLIENT: LazyLock<Client, fn() -> Client> = LazyLock::new(|| {
    Client::builder()
        .user_agent(UA)
        .build()
        .unwrap()
});

pub static MILKY_CLIENT: LazyLock<Client, fn() -> Client> = LazyLock::new(|| {
    let mut header = HeaderMap::new();
    header.insert("Content-Type", "application/json".parse().unwrap());
    header.insert(
        "Authorization",
        format!("Bearer {}", CONFIG.token).parse().unwrap(),
    );
    Client::builder().default_headers(header).build().unwrap()
});
