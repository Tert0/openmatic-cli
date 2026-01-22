use crate::error::{RoomNameError, TemperatureError, TemperatureOffsetError};
use serde::de::{Error, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt::{Display, Formatter};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RoomName(String);

impl RoomName {
    pub fn new_unchecked(name: String) -> Self {
        Self(name)
    }
}

impl Display for RoomName {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl TryFrom<String> for RoomName {
    type Error = RoomNameError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let utf16_len = value.chars().map(char::len_utf16).sum::<usize>();
        if utf16_len > 32 {
            return Err(RoomNameError::TooLong(value));
        }
        if value.ends_with('#') {
            return Err(RoomNameError::EndsWithHash(value));
        }
        Ok(Self(value))
    }
}

struct RoomNameVisitor;

impl<'de> Visitor<'de> for RoomNameVisitor {
    type Value = RoomName;

    fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "a non-empty string containing at most 32 chars")
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: Error,
    {
        RoomName::try_from(v.to_string()).map_err(Error::custom)
    }
}

impl<'de> Deserialize<'de> for RoomName {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_str(RoomNameVisitor)
    }
}

impl From<RoomName> for String {
    fn from(value: RoomName) -> Self {
        value.0
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Temperature(u8);

impl Temperature {
    pub fn from_raw(raw: u8) -> Result<Self, TemperatureError> {
        // 8°C - 28°C
        if !(16..=56).contains(&raw) {
            return Err(TemperatureError(raw as f32 * 0.5));
        }
        Ok(Self(raw))
    }
    pub fn from_value(value: f32) -> Result<Self, TemperatureError> {
        Self::from_raw((value * 2.0).round() as u8).map_err(|_| TemperatureError(value))
    }

    pub const fn from_value_unchecked(value: f32) -> Self {
        Self((value * 2.0).round() as u8)
    }

    pub fn into_raw(self) -> u8 {
        self.0
    }
}

impl Display for Temperature {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl From<Temperature> for f32 {
    fn from(value: Temperature) -> Self {
        0.5 * value.0 as f32
    }
}

impl Serialize for Temperature {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_f32((*self).into())
    }
}

struct TemperatureVisitor;

impl<'de> Visitor<'de> for TemperatureVisitor {
    type Value = Temperature;

    fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(
            formatter,
            "a temperature between as a float between 8 °C and 28 °C"
        )
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
    where
        E: Error,
    {
        Temperature::from_value(v as f32).map_err(Error::custom)
    }

    fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
    where
        E: Error,
    {
        Temperature::from_value(v as f32).map_err(Error::custom)
    }
}

impl<'de> Deserialize<'de> for Temperature {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_f64(TemperatureVisitor)
    }
}

struct TemperatureOffsetVisitor;

impl<'de> Visitor<'de> for TemperatureOffsetVisitor {
    type Value = TemperatureOffset;

    fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(
            formatter,
            "a temperature offset between as a float between -5°C and 5°C"
        )
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
    where
        E: Error,
    {
        TemperatureOffset::from_value(v as f32).map_err(Error::custom)
    }

    fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
    where
        E: Error,
    {
        TemperatureOffset::from_value(v as f32).map_err(Error::custom)
    }
}

impl<'de> Deserialize<'de> for TemperatureOffset {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_f64(TemperatureOffsetVisitor)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct TemperatureOffset(i8);

impl TemperatureOffset {
    pub fn from_raw(raw: i8) -> Result<Self, TemperatureOffsetError> {
        // -5°C - 5°C
        if !(-10..=10).contains(&raw) {
            return Err(TemperatureOffsetError(raw as f32 * 0.5));
        }
        Ok(Self(raw))
    }
    pub fn from_value(value: f32) -> Result<Self, TemperatureOffsetError> {
        Self::from_raw((value * 2.0).round() as i8).map_err(|_| TemperatureOffsetError(value))
    }

    pub const fn from_value_unchecked(value: f32) -> Self {
        Self((value * 2.0).round() as i8)
    }

    pub fn into_raw(self) -> i8 {
        self.0
    }
}

impl Display for TemperatureOffset {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl From<TemperatureOffset> for f32 {
    fn from(value: TemperatureOffset) -> Self {
        0.5 * value.0 as f32
    }
}

impl Serialize for TemperatureOffset {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_f32((*self).into())
    }
}

#[cfg(test)]
mod tests {
    use crate::codec::encode::PROGMATIC_EMPTY_ROOM_NAME;
    use crate::common::{RoomName, Temperature};
    use crate::error::RoomNameError;
    use serde_json::json;

    #[test]
    fn test_room_name() {
        // 32 ASCII chars
        assert!(RoomName::try_from("ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`".to_string()).is_ok());
        // 33 ASCII chars
        assert!(matches!(
            RoomName::try_from("ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`a".to_string()),
            Err(RoomNameError::TooLong(_))
        ));
        // 30 ASCII chars + long Unicode char (two 16-bit code units)
        assert!(RoomName::try_from("ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^𝛛".to_string()).is_ok());
        // 31 ASCII chars + long Unicode char (two 16-bit code units)
        assert!(matches!(
            RoomName::try_from("ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_𝛛".to_string()),
            Err(RoomNameError::TooLong(_))
        ));
        // Empty
        assert!(RoomName::try_from("".to_string()).is_ok());
        // only whitespace chars
        assert!(RoomName::try_from(" \t\u{2003}\u{200A}".to_string()).is_ok());
        // Ends with Hash
        assert!(matches!(
            RoomName::try_from("Room with Hash #".to_string()),
            Err(RoomNameError::EndsWithHash(_))
        ));

        // Default Room name
        let _ = RoomName::try_from(PROGMATIC_EMPTY_ROOM_NAME.to_string()).unwrap();
    }

    #[test]
    fn test_room_name_serde() {
        // Serialize
        assert_eq!(
            serde_json::to_value(RoomName::try_from("My test room".to_string()).unwrap()).unwrap(),
            json!("My test room")
        );

        // Deserialize
        assert_eq!(
            serde_json::from_value::<RoomName>(json!("My test room")).unwrap(),
            RoomName::try_from("My test room".to_string()).unwrap()
        );
        assert!(
            serde_json::from_value::<RoomName>(json!("ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`a"))
                .is_err()
        );
        assert!(serde_json::from_value::<RoomName>(json!("My Room#")).is_err());
    }

    #[test]
    fn test_temperature() {
        assert_eq!(Temperature::from_value(15.5).unwrap(), Temperature(31));
        assert_eq!(Temperature::from_value(13.25).unwrap(), Temperature(27));
        assert_eq!(Temperature::from_raw(44).unwrap(), Temperature(44));

        assert!(Temperature::from_raw(57).is_err());
        assert!(Temperature::from_value(-1.5).is_err());
        assert!(Temperature::from_value(7.7).is_err());
        assert!(Temperature::from_value(28.25).is_err());
    }

    #[test]
    fn test_temperature_serde() {
        // Serialize
        assert_eq!(
            serde_json::to_string(&Temperature::from_value(16.7).unwrap()).unwrap(),
            "16.5"
        );
        assert_eq!(
            serde_json::to_string(&Temperature::from_value(28.0).unwrap()).unwrap(),
            "28.0"
        );

        // Deserialize
        assert_eq!(
            serde_json::from_str::<Temperature>("22.5").unwrap(),
            Temperature::from_value(22.5).unwrap()
        );
        assert_eq!(
            serde_json::from_str::<Temperature>("18").unwrap(),
            Temperature::from_value(18.0).unwrap()
        );
        assert!(serde_json::from_str::<Temperature>("5").is_err());
        assert!(serde_json::from_str::<Temperature>("100").is_err());
    }
}
