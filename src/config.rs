use log::error;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::fs::File;
use std::io::{BufReader, Write};

const CONFIG_FILE_NAME: &str = "config.json";

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub token: String,
    pub port: u32,
    pub search_interval: u64,
    pub start_interval: u64,
    pub failed_try: u32,
    pub subscribe: HashMap<String, Data>,
}

#[derive(Serialize, Deserialize)]
pub struct Data {
    pub author: String,
    pub book_name: String,
    pub publish_groups: Vec<u32>,
    pub noice_groups: Vec<u32>,
}

impl Config {
    pub fn new() -> Self {
        Config {
            token: String::new(),
            port: 3080,
            search_interval: 300,
            start_interval: 60,
            failed_try: 3,
            subscribe: HashMap::new(),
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
