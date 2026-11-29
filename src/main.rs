use env_logger::Env;
use log::info;
use sf_time::subscribe_core;

fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
    info!("hello");
    tokio::runtime::Runtime::new().unwrap().block_on(subscribe_core::async_run());
}
