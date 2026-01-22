use thiserror::Error;

#[derive(Error, Debug)]
#[allow(clippy::enum_variant_names)]
pub enum TimeError {
    #[error("invalid hour {0} (expected <= 24)")]
    InvalidHour(u8),
    #[error("invalid minute {0} (expected < 60)")]
    InvalidMinute(u8),
    #[error("invalid time {0:02}:{1:02} (expected <= 24:00)")]
    InvalidTime(u8, u8),
}

#[derive(Error, Debug)]
pub enum RoomNameError {
    #[error("room name {0:?} is too long (expected <= 32 chars)")]
    TooLong(String),
    #[error("room name {0:?} ends with a '#'")]
    EndsWithHash(String),
}

#[derive(Error, Debug)]
#[error("invalid temperature {0} (expected 8°C <= x <= 28°C)")]
pub struct TemperatureError(pub f32);

#[derive(Error, Debug)]
#[error("invalid temperature offset {0} (expected -5°C <= x <= 5°C")]
pub struct TemperatureOffsetError(pub f32);
