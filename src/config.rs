use log::error;
use serde::{Deserialize, Serialize};
use std::fs;
use std::fs::File;
use std::io::{BufReader, Write};

const CONFIG_FILE_NAME: &str = "config.json";

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub token: String,
    pub port: u32,
    pub search_interval_secs: u64,
    pub jitter_secs: u64,
    pub start_interval_secs: u64,
    pub max_failed_tries: u32,
    pub suspend_duration_secs: u64,
    pub max_suspend_rounds: u32,
    pub subscribe: Vec<Data>,
}

#[derive(Serialize, Deserialize)]
pub struct Data {
    pub id: String,
    pub author: String,
    pub platform: Platform,
    pub book_name: String,
    pub publish_groups: Vec<u32>,
    pub notice_groups: Vec<u32>,
}

#[derive(Serialize, Deserialize)]
pub enum Platform {
    SFACG,
    TOMATO,
}

impl Config {
    pub fn new() -> Self {
        Config {
            token: String::new(),
            port: 3010,
            search_interval_secs: 300,
            jitter_secs: 30,
            start_interval_secs: 60,
            max_failed_tries: 3,
            suspend_duration_secs: 3600,
            max_suspend_rounds: 3,
            subscribe: Vec::new(),
        }
    }

    fn to_string(&self) -> String {
        serde_json::to_string_pretty(self).unwrap()
    }

    pub fn read_config() -> Self {
        if fs::exists(CONFIG_FILE_NAME).unwrap() {
            let f = File::open(CONFIG_FILE_NAME).unwrap();
            serde_json::from_reader(BufReader::new(f)).unwrap_or_else(|_| {
                error!("读取配置文件出现错误, 使用默认值");
                Self::use_default()
            })
        } else {
            Self::use_default()
        }
    }

    fn use_default() -> Self {
        let default = Self::new();
        let mut f = File::create(CONFIG_FILE_NAME).unwrap();
        f.write_all(default.to_string().as_bytes()).unwrap();
        default
    }
}
