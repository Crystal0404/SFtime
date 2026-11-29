use log::info;
use sf_time::subscribe_core;

fn main() {
    sf_time::utils::init_logger();
    info!("SFTime版本: {}", env!("CARGO_PKG_VERSION"));
    tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(subscribe_core::async_run());
}
