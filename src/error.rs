use jiff::Error as JError;
use reqwest::Error as RError;
use scraper::error::SelectorErrorKind;

#[derive(Debug)]
pub enum ParserError {
    NetworkError,
    ParserTimeError,
    SelectorError,
    NoneError,
    ParserFailedError,
}

impl From<RError> for ParserError {
    fn from(_: RError) -> Self {
        Self::NetworkError
    }
}

impl From<JError> for ParserError {
    fn from(_: JError) -> Self {
        Self::ParserTimeError
    }
}

impl From<SelectorErrorKind> for ParserError {
    fn from(_: SelectorErrorKind) -> Self {
        Self::SelectorError
    }
}
