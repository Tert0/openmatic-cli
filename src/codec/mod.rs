use crate::common::{RoomName, Temperature, TemperatureOffset};
use crate::datetime::{DateTime, Time, TimeInterval};

pub mod decode;
pub mod encode;
pub mod error;

#[derive(Clone, Debug, PartialEq)]
pub struct ProgmaticVacation {
    pub start: DateTime,
    pub end: DateTime,
    pub temperature: Temperature,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProgmaticRoom {
    pub name: RoomName,
    pub settings: ProgmaticRoomSettings,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProgmaticRoomSettings {
    pub time_intervals_per_day: [[Option<TimeInterval>; 4]; 7],
    pub vacations: [Option<ProgmaticVacation>; 8],
    pub child_lock: bool,
    pub temperature_low: Temperature,
    pub temperature_high: Temperature,
    pub temperature_offset: TemperatureOffset,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProgmaticProfile {
    pub datetime: DateTime,
    pub revision: u8,
    pub rooms: [Option<ProgmaticRoom>; 10],
}
