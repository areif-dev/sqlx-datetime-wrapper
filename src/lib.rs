use std::str::FromStr;

use serde::{Deserialize, Serialize};
use sqlx::{
    Decode, Encode, Sqlite, Type,
    sqlite::SqliteArgumentValue,
    types::chrono::{DateTime, FixedOffset},
};

#[derive(Debug, Serialize, Deserialize)]
pub enum WrapperError {
    ParseError(String),
}

impl std::fmt::Display for WrapperError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for WrapperError {}

#[derive(Debug, Serialize, Deserialize)]
pub enum DateTimeWrapper {
    Some(DateTime<FixedOffset>),
    Err(WrapperError),
    None,
}

impl From<String> for DateTimeWrapper {
    fn from(value: String) -> Self {
        match DateTime::parse_from_rfc3339(&value) {
            Ok(d) => DateTimeWrapper::Some(d),
            Err(e) => DateTimeWrapper::Err(WrapperError::ParseError(e.to_string())),
        }
    }
}

impl From<Option<String>> for DateTimeWrapper {
    fn from(value: Option<String>) -> Self {
        let Some(value) = value else {
            return DateTimeWrapper::None;
        };
        match DateTime::parse_from_rfc3339(&value) {
            Ok(d) => DateTimeWrapper::Some(d),
            Err(e) => DateTimeWrapper::Err(WrapperError::ParseError(e.to_string())),
        }
    }
}

impl FromStr for DateTimeWrapper {
    type Err = WrapperError;
    fn from_str(s: &str) -> Result<Self, <DateTimeWrapper as FromStr>::Err> {
        let s = s.to_string();
        Ok(DateTimeWrapper::from(s))
    }
}

impl Encode<'_, Sqlite> for DateTimeWrapper {
    fn encode(
        self,
        buf: &mut <Sqlite as sqlx::Database>::ArgumentBuffer<'_>,
    ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError>
    where
        Self: Sized,
    {
        match self {
            DateTimeWrapper::None => {
                buf.push(SqliteArgumentValue::Null);
                return Ok(sqlx::encode::IsNull::Yes);
            }
            DateTimeWrapper::Some(d) => {
                buf.push(SqliteArgumentValue::Text(d.to_rfc3339().into()));
                return Ok(sqlx::encode::IsNull::No);
            }
            DateTimeWrapper::Err(e) => {
                return Err(Box::new(e));
            }
        }
    }

    fn encode_by_ref(
        &self,
        buf: &mut <Sqlite as sqlx::Database>::ArgumentBuffer<'_>,
    ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
        match self {
            Self::None => {
                buf.push(SqliteArgumentValue::Null);
                return Ok(sqlx::encode::IsNull::Yes);
            }
            Self::Some(d) => {
                buf.push(SqliteArgumentValue::Text(d.to_rfc3339().into()));
                return Ok(sqlx::encode::IsNull::No);
            }
            Self::Err(e) => match e {
                WrapperError::ParseError(f) => {
                    return Err(Box::new(WrapperError::ParseError(f.to_string())));
                }
            },
        }
    }
}

impl<'r> Decode<'r, Sqlite> for DateTimeWrapper {
    fn decode(
        value: <Sqlite as sqlx::Database>::ValueRef<'r>,
    ) -> Result<Self, sqlx::error::BoxDynError> {
        let value = <&str as Decode<Sqlite>>::decode(value)?;
        Ok(value.parse()?)
    }
}

impl Type<Sqlite> for DateTimeWrapper {
    fn type_info() -> <Sqlite as sqlx::Database>::TypeInfo {
        <String as Type<Sqlite>>::type_info()
    }
}

impl From<DateTime<FixedOffset>> for DateTimeWrapper {
    fn from(value: DateTime<FixedOffset>) -> Self {
        DateTimeWrapper::Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
