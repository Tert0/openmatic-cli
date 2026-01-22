use crate::error::TimeError;
use serde::de::{Error, SeqAccess, Unexpected, Visitor};
use serde::ser::SerializeTuple;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt::{Display, Formatter};
use time::macros::format_description;

macro_rules! seq_next_element {
    ($self:ident, $seq:ident, $n:expr) => {
        match ($seq).next_element()? {
            Some(value) => value,
            None => return Err(Error::invalid_length($n, &($self))),
        }
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct Time {
    hour: u8,
    minute: u8,
}

impl Time {
    pub fn from_hm(hour: u8, minute: u8) -> Result<Self, TimeError> {
        if hour == 24 {
            if minute != 0 {
                return Err(TimeError::InvalidTime(hour, minute));
            }
        } else if hour > 24 {
            return Err(TimeError::InvalidHour(hour));
        }
        if minute >= 60 {
            return Err(TimeError::InvalidMinute(minute));
        }
        Ok(Self { hour, minute })
    }

    pub fn minute(&self) -> u8 {
        self.minute
    }

    pub fn hour(&self) -> u8 {
        self.hour
    }
}

impl Display for Time {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}:{:02}", self.hour(), self.minute())
    }
}

struct TimeVisitor;

impl<'de> Visitor<'de> for TimeVisitor {
    type Value = Time;

    fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(
            formatter,
            "a time in HH:MM format as a string or a sequence of two integers"
        )
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: Error,
    {
        if let Some((hour_str, minute_str)) = v.split_once(":") {
            let hour = hour_str
                .parse()
                .map_err(|_| Error::invalid_value(Unexpected::Str(v), &self))?;
            let minute = minute_str
                .parse()
                .map_err(|_| Error::invalid_value(Unexpected::Str(v), &self))?;
            Time::from_hm(hour, minute).map_err(Error::custom)
        } else {
            Err(Error::invalid_value(Unexpected::Str(v), &self))
        }
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let hour = seq_next_element!(self, seq, 0);
        let minute = seq_next_element!(self, seq, 1);
        Time::from_hm(hour, minute).map_err(Error::custom)
    }
}

impl<'de> Deserialize<'de> for Time {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(TimeVisitor)
    }
}

impl Serialize for Time {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format!("{:02}:{:02}", self.hour, self.minute))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DateTime(time::PrimitiveDateTime);

impl DateTime {
    pub fn new(time: time::Time, date: time::Date) -> Self {
        Self(time::PrimitiveDateTime::new(date, time))
    }

    pub fn now() -> Result<Self, time::error::IndeterminateOffset> {
        let current_time = time::OffsetDateTime::now_local()?;
        Ok(Self::new(current_time.time(), current_time.date()))
    }

    pub fn minute(&self) -> u8 {
        self.0.minute()
    }

    pub fn hour(&self) -> u8 {
        self.0.hour()
    }

    pub fn day(&self) -> u8 {
        self.0.day()
    }

    pub fn month(&self) -> u8 {
        self.0.month() as u8
    }

    pub fn year(&self) -> i32 {
        self.0.year()
    }
}

impl From<time::PrimitiveDateTime> for DateTime {
    fn from(value: time::PrimitiveDateTime) -> Self {
        Self(value)
    }
}

impl From<DateTime> for time::PrimitiveDateTime {
    fn from(value: DateTime) -> Self {
        value.0
    }
}

impl Display for DateTime {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:02}:{:02} {:02}.{:02}.{}",
            self.hour(),
            self.minute(),
            self.day(),
            self.month(),
            self.year()
        )
    }
}

struct DateTimeVisitor;

impl<'de> Visitor<'de> for DateTimeVisitor {
    type Value = DateTime;

    fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(
            formatter,
            "a datetime as a string or a sequence of five integers"
        )
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: Error,
    {
        let format = format_description!(
            "[hour padding:none]:[minute padding:none] [day padding:none].[month padding:none].[year]"
        );
        Ok(time::PrimitiveDateTime::parse(v, &format)
            .map_err(Error::custom)?
            .into())
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let hour = seq_next_element!(self, seq, 0);
        let minutes = seq_next_element!(self, seq, 1);
        let day = seq_next_element!(self, seq, 2);
        let month: u8 = seq_next_element!(self, seq, 3);
        let month = month.try_into().map_err(Error::custom)?;
        let year = seq_next_element!(self, seq, 4);

        Ok(DateTime::new(
            time::Time::from_hms(hour, minutes, 0).map_err(Error::custom)?,
            time::Date::from_calendar_date(year, month, day).map_err(Error::custom)?,
        ))
    }
}

impl<'de> Deserialize<'de> for DateTime {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(DateTimeVisitor)
    }
}

impl Serialize for DateTime {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let format = format_description!("[hour]:[minute] [day].[month].[year]");

        if let Ok(datetime_string) = self.0.format(format) {
            serializer.serialize_str(&datetime_string)
        } else {
            let mut seq = serializer.serialize_tuple(5)?;
            seq.serialize_element(&self.hour())?;
            seq.serialize_element(&self.minute())?;

            seq.serialize_element(&self.day())?;
            seq.serialize_element(&self.month())?;
            seq.serialize_element(&self.year())?;
            seq.end()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimeInterval {
    start: Time,
    end: Time,
}

impl TimeInterval {
    pub fn new(start: Time, end: Time) -> Self {
        Self { start, end }
    }

    pub fn start(&self) -> &Time {
        &self.start
    }

    pub fn end(&self) -> &Time {
        &self.end
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Hash, PartialEq, Eq)]
pub enum Weekday {
    Monday = 0,
    Tuesday = 1,
    Wednesday = 2,
    Thursday = 3,
    Friday = 4,
    Saturday = 5,
    Sunday = 6,
}

pub const WEEKDAYS: &[Weekday] = &[
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

#[cfg(test)]
mod tests {
    use crate::datetime::{DateTime, Time};
    use time::Date;

    #[test]
    fn test_time() {
        let time = Time::from_hm(13, 43).unwrap();
        assert_eq!((time.hour(), time.minute()), (13, 43));
        assert_eq!(format!("{time}"), "13:43");

        let time = Time::from_hm(24, 0).unwrap();
        assert_eq!((time.hour(), time.minute), (24, 0));

        assert!(Time::from_hm(25, 0).is_err());
        assert!(Time::from_hm(13, 62).is_err());
        assert!(Time::from_hm(24, 1).is_err());
    }

    #[test]
    fn test_time_deserialize() {
        let time: Time = serde_json::from_str(r#""16:27""#).unwrap();
        assert_eq!((time.hour(), time.minute()), (16, 27));

        let time: Time = serde_json::from_str(r#""7:3""#).unwrap();
        assert_eq!((time.hour(), time.minute()), (7, 3));

        let time: Time = serde_json::from_str(r#"[16, 27]"#).unwrap();
        assert_eq!((time.hour(), time.minute()), (16, 27));
    }

    #[test]
    fn test_datetime() {
        let time = time::Time::from_hms(12, 30, 0).unwrap();
        let datetime = DateTime::new(
            time,
            Date::from_calendar_date(2020, 3.try_into().unwrap(), 15).unwrap(),
        );
        assert_eq!(
            (
                datetime.hour(),
                datetime.minute(),
                datetime.day(),
                datetime.month(),
                datetime.year()
            ),
            (12, 30, 15, 3, 2020)
        );
        assert_eq!(format!("{datetime}"), "12:30 15.03.2020");

        let _ = DateTime::now().unwrap();
    }

    #[test]
    fn test_datetime_deserialize() {
        let datetime: DateTime = serde_json::from_str(r#""2:34 20.8.2021""#).unwrap();
        assert_eq!(
            (
                datetime.hour(),
                datetime.minute(),
                datetime.day(),
                datetime.month(),
                datetime.year()
            ),
            (2, 34, 20, 8, 2021)
        );

        let datetime: DateTime = serde_json::from_str(r#"[2, 34, 20, 8, 2021]"#).unwrap();
        assert_eq!(
            (
                datetime.hour(),
                datetime.minute(),
                datetime.day(),
                datetime.month(),
                datetime.year()
            ),
            (2, 34, 20, 8, 2021)
        );
    }
}
