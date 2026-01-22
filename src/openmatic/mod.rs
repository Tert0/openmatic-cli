mod error;

use crate::codec::encode::PROGMATIC_EMPTY_ROOM_NAME;
use crate::codec::{ProgmaticProfile, ProgmaticRoom, ProgmaticRoomSettings, ProgmaticVacation};
use crate::common::{RoomName, Temperature, TemperatureOffset};
use crate::datetime::{DateTime, TimeInterval, WEEKDAYS, Weekday};
use crate::openmatic::error::Error;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OpenmaticVacation {
    start: DateTime,
    end: DateTime,
    temperature: Temperature,
}

impl From<OpenmaticVacation> for ProgmaticVacation {
    fn from(value: OpenmaticVacation) -> Self {
        Self {
            start: value.start,
            end: value.end,
            temperature: value.temperature,
        }
    }
}

impl From<ProgmaticVacation> for OpenmaticVacation {
    fn from(value: ProgmaticVacation) -> Self {
        Self {
            start: value.start,
            end: value.end,
            temperature: value.temperature,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OpenmaticRoom {
    name: Option<RoomName>,
    #[serde(rename = "schedule")]
    time_intervals_per_day: HashMap<Weekday, Vec<TimeInterval>>,
    #[serde(default)]
    vacations: Vec<OpenmaticVacation>,
    #[serde(default)]
    child_lock: bool,
    temperature_low: Temperature,
    temperature_high: Temperature,
    #[serde(default)]
    temperature_offset: TemperatureOffset,
}

impl TryFrom<OpenmaticRoom> for ProgmaticRoom {
    type Error = Error;

    fn try_from(value: OpenmaticRoom) -> Result<Self, Self::Error> {
        let mut time_intervals_per_day = [const { [const { None }; 4] }; 7];

        for (weekday, time_intervals) in value.time_intervals_per_day.into_iter() {
            if time_intervals.len() > 4 {
                return Err(Error::TooManyTimeIntervals(time_intervals.len(), weekday));
            }

            for (i, time_interval) in time_intervals.into_iter().enumerate() {
                time_intervals_per_day[weekday as usize][i] = Some(time_interval);
            }
        }

        let mut vacations = [const { None }; 8];

        for (i, vacation) in value.vacations.into_iter().enumerate() {
            vacations[i] = Some(vacation.into());
        }

        Ok(Self {
            name: value
                .name
                .unwrap_or_else(|| RoomName::new_unchecked(PROGMATIC_EMPTY_ROOM_NAME.to_string())), // There is a test case checking this constant
            settings: ProgmaticRoomSettings {
                time_intervals_per_day,
                vacations,
                child_lock: value.child_lock,
                temperature_low: value.temperature_low,
                temperature_high: value.temperature_high,
                temperature_offset: value.temperature_offset,
            },
        })
    }
}

impl From<ProgmaticRoom> for OpenmaticRoom {
    fn from(value: ProgmaticRoom) -> Self {
        let mut time_intervals_per_day = HashMap::new();

        for (weekday, time_intervals) in WEEKDAYS.iter().zip(value.settings.time_intervals_per_day)
        {
            let time_intervals: Vec<TimeInterval> = time_intervals.into_iter().flatten().collect();
            if !time_intervals.is_empty() {
                time_intervals_per_day.insert(*weekday, time_intervals);
            }
        }

        let vacations = value
            .settings
            .vacations
            .into_iter()
            .flatten()
            .map(Into::into)
            .collect();

        Self {
            name: Some(value.name),
            time_intervals_per_day,
            vacations,
            child_lock: value.settings.child_lock,
            temperature_low: value.settings.temperature_low,
            temperature_high: value.settings.temperature_high,
            temperature_offset: value.settings.temperature_offset,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OpenmaticProfile {
    #[serde(default)]
    revision: u8,
    #[serde(default)]
    datetime: Option<DateTime>,
    rooms: Vec<OpenmaticRoom>,
}

impl TryFrom<OpenmaticProfile> for ProgmaticProfile {
    type Error = Error;

    fn try_from(value: OpenmaticProfile) -> Result<Self, Self::Error> {
        let datetime = match value.datetime {
            Some(datetime) => datetime,
            None => DateTime::now()?,
        };

        let mut rooms = [const { None }; 10];

        if value.rooms.len() > 10 {
            return Err(Error::TooManyRooms(value.rooms.len()));
        }

        for (i, openmatic_room) in value.rooms.into_iter().enumerate() {
            rooms[i] = Some(openmatic_room.try_into()?);
        }

        Ok(Self {
            datetime,
            revision: value.revision,
            rooms,
        })
    }
}

impl From<ProgmaticProfile> for OpenmaticProfile {
    fn from(value: ProgmaticProfile) -> Self {
        Self {
            revision: value.revision,
            datetime: Some(value.datetime),
            rooms: value.rooms.into_iter().flatten().map(Into::into).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::codec::{ProgmaticProfile, ProgmaticRoom, ProgmaticRoomSettings, ProgmaticVacation};
    use crate::common::{RoomName, Temperature, TemperatureOffset};
    use crate::datetime::{DateTime, Time, TimeInterval, Weekday};
    use crate::openmatic::{OpenmaticProfile, OpenmaticRoom, OpenmaticVacation};
    use serde_json::json;
    use std::collections::HashMap;
    use time::{Date, Month};

    #[test]
    fn test_convert_openmatic_progmatic() {
        let datetime = DateTime::new(
            time::Time::from_hms(12, 30, 0).unwrap(),
            Date::from_calendar_date(2020, Month::November, 9).unwrap(),
        );
        let time_interval_1 =
            TimeInterval::new(Time::from_hm(0, 0).unwrap(), Time::from_hm(10, 30).unwrap());
        let time_interval_2 = TimeInterval::new(
            Time::from_hm(20, 30).unwrap(),
            Time::from_hm(24, 00).unwrap(),
        );
        let vacation_start = DateTime::new(
            time::Time::from_hms(10, 0, 0).unwrap(),
            Date::from_calendar_date(2021, Month::January, 5).unwrap(),
        );
        let vacation_end = DateTime::new(
            time::Time::from_hms(19, 30, 0).unwrap(),
            Date::from_calendar_date(2021, Month::January, 6).unwrap(),
        );

        let openmatic_profile = OpenmaticProfile {
            revision: 2,
            datetime: Some(datetime.clone()),
            rooms: vec![OpenmaticRoom {
                name: Some(RoomName::try_from("A test room".to_string()).unwrap()),
                time_intervals_per_day: HashMap::from([(
                    Weekday::Monday,
                    vec![time_interval_1.clone(), time_interval_2.clone()],
                )]),
                vacations: vec![OpenmaticVacation {
                    start: vacation_start.clone(),
                    end: vacation_end.clone(),
                    temperature: Temperature::from_value_unchecked(15.0),
                }],
                child_lock: false,
                temperature_low: Temperature::from_value_unchecked(19.0),
                temperature_high: Temperature::from_value_unchecked(23.0),
                temperature_offset: TemperatureOffset::from_value(1.5).unwrap(),
            }],
        };

        let progmatic_profile = ProgmaticProfile {
            datetime,
            revision: 2,
            rooms: [
                Some(ProgmaticRoom {
                    name: RoomName::try_from("A test room".to_string()).unwrap(),
                    settings: ProgmaticRoomSettings {
                        time_intervals_per_day: [
                            [Some(time_interval_1), Some(time_interval_2), None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                        ],
                        vacations: [
                            Some(ProgmaticVacation {
                                start: vacation_start,
                                end: vacation_end,
                                temperature: Temperature::from_value_unchecked(15.0),
                            }),
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                        ],
                        child_lock: false,
                        temperature_low: Temperature::from_value_unchecked(19.0),
                        temperature_high: Temperature::from_value_unchecked(23.0),
                        temperature_offset: TemperatureOffset::from_value(1.5).unwrap(),
                    },
                }),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            ],
        };

        // OPENmatic to PROGmatic
        assert_eq!(
            progmatic_profile.clone(),
            openmatic_profile.clone().try_into().unwrap()
        );

        // PROGmatic to OPENmatic
        assert_eq!(openmatic_profile, progmatic_profile.into());
    }

    #[test]
    fn test_openmatic_profile_serialize() {
        let openmatic_profile = OpenmaticProfile {
            revision: 1,
            datetime: Some(DateTime::new(
                time::Time::from_hms(15, 32, 0).unwrap(),
                Date::from_calendar_date(2020, 3.try_into().unwrap(), 15).unwrap(),
            )),
            rooms: vec![OpenmaticRoom {
                name: Some(RoomName::try_from("My room".to_string()).unwrap()),
                time_intervals_per_day: HashMap::from([(
                    Weekday::Monday,
                    vec![
                        TimeInterval::new(
                            Time::from_hm(12, 30).unwrap(),
                            Time::from_hm(16, 30).unwrap(),
                        ),
                        TimeInterval::new(
                            Time::from_hm(22, 30).unwrap(),
                            Time::from_hm(24, 0).unwrap(),
                        ),
                    ],
                )]),
                vacations: vec![OpenmaticVacation {
                    start: DateTime::new(
                        time::Time::from_hms(11, 20, 0).unwrap(),
                        Date::from_calendar_date(2020, 3.try_into().unwrap(), 3).unwrap(),
                    ),
                    end: DateTime::new(
                        time::Time::from_hms(18, 30, 0).unwrap(),
                        Date::from_calendar_date(2020, 3.try_into().unwrap(), 10).unwrap(),
                    ),
                    temperature: Temperature::from_value_unchecked(15.0),
                }],
                child_lock: false,
                temperature_low: Temperature::from_value_unchecked(18.0),
                temperature_high: Temperature::from_value_unchecked(22.0),
                temperature_offset: TemperatureOffset::from_value(1.0).unwrap(),
            }],
        };

        assert_eq!(
            serde_json::to_value(&openmatic_profile).unwrap(),
            json!({
                "revision": 1,
                "datetime": "15:32 15.03.2020",
                "rooms": [
                    {
                        "name": "My room",
                        "schedule": {
                            "Monday": [
                                {
                                    "start": "12:30",
                                    "end": "16:30"
                                },
                                {
                                    "start": "22:30",
                                    "end": "24:00"
                                }
                            ]
                        },
                        "vacations": [
                            {
                                "start": "11:20 03.03.2020",
                                "end": "18:30 10.03.2020",
                                "temperature": 15.0
                            }
                        ],
                        "temperature_low": 18.0,
                        "temperature_high": 22.0,
                        "temperature_offset": 1.0,
                        "child_lock": false
                    }
                ]
            })
        )
    }
}
