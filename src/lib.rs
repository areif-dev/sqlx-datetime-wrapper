use std::str::FromStr;

use serde::{Deserialize, Serialize};
use sqlx::{
    Decode, Encode, Sqlite, Type,
    sqlite::SqliteArgumentValue,
    types::chrono::{DateTime, FixedOffset},
};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum WrapperError {
    ParseError(String),
}

impl std::fmt::Display for WrapperError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for WrapperError {}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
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

impl DateTimeWrapper {
    /// Consumes `self` and returns the underlying [`DateTime<FixedOffset>`] if `self` is `Some`.
    /// Panics if `self` is `Err` or `None`
    pub fn unwrap(self) -> DateTime<FixedOffset> {
        match self {
            DateTimeWrapper::Some(d) => d,
            DateTimeWrapper::Err(e) => {
                panic!(
                    "called `DateTimeWrapper::unwrap() on an `Err` value {:?}",
                    e
                );
            }
            DateTimeWrapper::None => {
                panic!("called `DateTimeWrapper::unwrap()` on a `None` value");
            }
        }
    }

    /// Consumes `self` and returns the underlying [`WrapperError`] if `self` is `Err`. Panics if
    /// `self` is not `Err`
    pub fn unwrap_err(self) -> WrapperError {
        match self {
            DateTimeWrapper::Some(d) => {
                panic!(
                    "called `DateTimeWrapper::unwrap_err()` on a `Some` value {:?}",
                    d
                );
            }
            DateTimeWrapper::None => {
                panic!("called `DateTimeWrapper::unwrap_err()` on a `None` value");
            }
            DateTimeWrapper::Err(e) => e,
        }
    }

    /// `true` if `self` contains a valid [`DateTime`]. `false` if `self` is
    /// [`DateTimeWrapper::None`] or [`DateTimeWrapper::Err`]
    pub fn is_some(&self) -> bool {
        match self {
            DateTimeWrapper::Some(_) => true,
            _ => false,
        }
    }

    /// `true` if `self` is [`DateTimeWrapper::None`]. `false` if `self` contains a
    /// valid [`DateTime`] or is [`DateTimeWrapper::Err`]
    pub fn is_none(&self) -> bool {
        match self {
            DateTimeWrapper::None => true,
            _ => false,
        }
    }

    /// `true` if `self` is [`DateTimeWrapper::Err`]. `false` if `self` contains a
    /// valid [`DateTime`] or is [`DateTimeWrapper::None`]
    pub fn is_err(&self) -> bool {
        match self {
            DateTimeWrapper::Err(_) => true,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use sqlx::SqlitePool;

    use super::*;

    async fn setup_test_db() -> SqlitePool {
        let create_stmt = r"create table if not exists Test (
            id integer primary key autoincrement,
            starts_at text not null,
            ends_at text not null
        );";
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        sqlx::query(create_stmt).execute(&pool).await.unwrap();
        pool
    }

    #[test]
    fn test_is_some() {
        let some_good_str = DateTimeWrapper::from(Some(String::from("2026-09-15T13:13:00+00:00")));
        let some_bad_str = DateTimeWrapper::from(Some(String::from("2025-10-11")));
        let none = DateTimeWrapper::from(None);
        assert!(some_good_str.is_some());
        assert!(!some_bad_str.is_some());
        assert!(!none.is_some());
    }

    #[test]
    fn test_is_none() {
        let some_good_str = DateTimeWrapper::from(Some(String::from("2009-12-19T00:00+00:00")));
        let some_bad_str = DateTimeWrapper::from(Some(String::from("2011-11-11T11:11")));
        let none = DateTimeWrapper::from(None);
        assert!(!some_good_str.is_none());
        assert!(!some_bad_str.is_none());
        assert!(none.is_none());
    }

    #[test]
    fn test_is_err() {
        let some_good_str = DateTimeWrapper::from(Some(String::from("2000-01-01T14:23:00+10:00")));
        let some_bad_str = DateTimeWrapper::from(Some(String::from("2011-11-11T11:11")));
        let none = DateTimeWrapper::from(None);
        assert!(!some_good_str.is_err());
        assert!(some_bad_str.is_err());
        assert!(!none.is_err());
    }

    #[test]
    fn test_from_opt_str() {
        let some_good_str = DateTimeWrapper::from(Some(String::from("2025-11-14T12:23:00-04:00")));
        let some_bad_str = DateTimeWrapper::from(Some(String::from("REEE")));
        let none = DateTimeWrapper::from(None);
        assert_eq!(
            some_good_str,
            DateTimeWrapper::Some(
                DateTime::parse_from_rfc3339("2025-11-14T12:23:00-04:00").unwrap()
            )
        );
        assert!(some_bad_str.is_err());
        assert!(none.is_none());
    }

    #[test]
    fn test_from_str() {
        let good = DateTimeWrapper::from_str("2025-11-11T11:11:11-00:00");
        let bad = DateTimeWrapper::from_str("jlkadjfalk");
        assert_eq!(
            good,
            Ok(DateTimeWrapper::Some(
                Utc.with_ymd_and_hms(2025, 11, 11, 11, 11, 11)
                    .unwrap()
                    .into()
            ))
        );
        assert!(bad.unwrap().is_err());
    }

    #[test]
    fn test_good_unwrap() {
        let good = DateTimeWrapper::Some(
            Utc.with_ymd_and_hms(2025, 10, 10, 10, 10, 10)
                .unwrap()
                .into(),
        );
        assert_eq!(
            good.unwrap(),
            Utc.with_ymd_and_hms(2025, 10, 10, 10, 10, 10).unwrap()
        );
    }

    #[test]
    #[should_panic]
    fn test_bad_unwrap() {
        let bad = DateTimeWrapper::Err(WrapperError::ParseError(String::from("REEE")));
        bad.unwrap();
    }

    #[test]
    #[should_panic]
    fn test_none_unwrap() {
        let bad = DateTimeWrapper::None;
        bad.unwrap();
    }

    #[tokio::test]
    async fn test_db_conversions() {
        let pool = setup_test_db().await;
        let start = DateTimeWrapper::from_str("2025-11-11T11:11:11-04:00").unwrap();
        let end = DateTimeWrapper::from_str("2025-11-12T23:11:11-04:00").unwrap();
        sqlx::query("insert into Test (starts_at, ends_at) values (?, ?)")
            .bind(&start)
            .bind(&end)
            .execute(&pool)
            .await
            .unwrap();

        let value: Vec<(i64, DateTimeWrapper, DateTimeWrapper)> =
            sqlx::query_as("select * from Test;")
                .fetch_all(&pool)
                .await
                .unwrap();

        assert_eq!(vec![(1, start, end)], value);
    }
}
