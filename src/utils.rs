use env_logger::Env;
use jiff::Span;
use jiff::civil::DateTime;
use jiff::{Error as JError, SpanTotal, Unit, ZonedDateTime};
use std::io::Write;

pub fn init_logger() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info"))
        .format(|buf, record| {
            let time_format = format_time(get_now());
            let level_style = buf.default_level_style(record.level());
            writeln!(
                buf,
                "[{} {level_style}({}){level_style:#}]: {}",
                time_format,
                record.level(),
                record.args()
            )
        })
        .init();
}

pub fn format_time(time: DateTime) -> String {
    format!(
        "{}/{:02}/{:02} {:02}:{:02}:{:02}",
        time.year(),
        time.month(),
        time.day(),
        time.hour(),
        time.minute(),
        time.second()
    )
}

pub fn parser_sfacg_time(time: &str) -> Result<DateTime, JError> {
    DateTime::strptime("更新：%Y/%m/%d %H:%M:%S", time)
}

pub fn parser_tomato_time(time: &str) -> Result<DateTime, JError> {
    DateTime::strptime("%Y-%m-%d %H:%M", time)
}

pub fn get_now() -> DateTime {
    ZonedDateTime::now().datetime()
}

pub fn get_diff_min(span: Span) -> u64 {
    span.total(SpanTotal::from(Unit::Minute).days_are_24_hours())
        .unwrap() as u64
}
