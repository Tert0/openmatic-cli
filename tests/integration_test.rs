use openmatic::codec::decode::decode_progmatic_profile;
use openmatic::codec::encode::encode_progmatic_profile;
use openmatic::codec::{ProgmaticProfile, ProgmaticRoom, ProgmaticRoomSettings};
use openmatic::common::{RoomName, Temperature, TemperatureOffset};
use openmatic::datetime;
use openmatic::datetime::{DateTime, TimeInterval};
use openmatic::openmatic::OpenmaticProfile;
use time::{Date, Time};

#[test]
fn test_progmatic_codec() {
    let profile_data = include_bytes!("data/TestProfile.dat");
    let progmatic_profile = decode_progmatic_profile(&mut &profile_data[..]).unwrap();

    fn time(hour: u8, minute: u8) -> datetime::Time {
        datetime::Time::from_hm(hour, minute).unwrap()
    }

    assert_eq!(
        progmatic_profile,
        (ProgmaticProfile {
            datetime: DateTime::new(
                Time::from_hms(20, 12, 0).unwrap(),
                Date::from_calendar_date(2026, 1.try_into().unwrap(), 22).unwrap()
            ),
            revision: 4,
            rooms: [
                Some(ProgmaticRoom {
                    name: RoomName::try_from(" Test Room 1".to_string()).unwrap(),
                    settings: ProgmaticRoomSettings {
                        time_intervals_per_day: [
                            [
                                Some(TimeInterval::new(time(0, 0), time(2, 0))),
                                Some(TimeInterval::new(time(7, 0), time(8, 30))),
                                Some(TimeInterval::new(time(18, 0), time(24, 0))),
                                None
                            ],
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                            [
                                Some(TimeInterval::new(time(0, 0), time(24, 0))),
                                None,
                                None,
                                None
                            ],
                            [
                                Some(TimeInterval::new(time(1, 50), time(3, 30))),
                                Some(TimeInterval::new(time(9, 0), time(11, 10))),
                                Some(TimeInterval::new(time(18, 20), time(20, 0))),
                                None
                            ],
                            [None, None, None, None]
                        ],
                        vacations: [None, None, None, None, None, None, None, None],
                        child_lock: false,
                        temperature_low: Temperature::from_value_unchecked(18.0),
                        temperature_high: Temperature::from_value_unchecked(21.5),
                        temperature_offset: TemperatureOffset::from_value(-0.5).unwrap(),
                    },
                }),
                Some(ProgmaticRoom {
                    name: RoomName::try_from(" Test Room 2".to_string()).unwrap(),
                    settings: ProgmaticRoomSettings {
                        time_intervals_per_day: [
                            [
                                Some(TimeInterval::new(time(0, 0), time(1, 0))),
                                Some(TimeInterval::new(time(18, 0), time(24, 0))),
                                None,
                                None
                            ],
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None]
                        ],
                        vacations: [None, None, None, None, None, None, None, None],
                        child_lock: false,
                        temperature_low: Temperature::from_value_unchecked(16.0),
                        temperature_high: Temperature::from_value_unchecked(21.0),
                        temperature_offset: TemperatureOffset::from_value(1.0).unwrap(),
                    },
                }),
                Some(ProgmaticRoom {
                    name: RoomName::try_from("".to_string()).unwrap(),
                    settings: ProgmaticRoomSettings {
                        time_intervals_per_day: [
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                            [None, None, None, None],
                            [
                                Some(TimeInterval::new(time(0, 0), time(24, 0))),
                                None,
                                None,
                                None
                            ]
                        ],
                        vacations: [None, None, None, None, None, None, None, None],
                        child_lock: true,
                        temperature_low: Temperature::from_value(16.0).unwrap(),
                        temperature_high: Temperature::from_value(21.0).unwrap(),
                        temperature_offset: Default::default(),
                    },
                }),
                None,
                None,
                None,
                None,
                None,
                None,
                None
            ],
        })
    );

    let mut profile_data_2 = Vec::new();
    encode_progmatic_profile(&mut profile_data_2, &progmatic_profile).unwrap();
    assert_eq!(profile_data, profile_data_2.as_slice());
}

#[test]
fn test_openmatic_codec() {
    let openmatic_json: serde_json::Value =
        serde_json::from_str(include_str!("data/TestProfile.json")).unwrap();

    // Deserialize OPENmatic profile
    let openmatic_profile: OpenmaticProfile =
        serde_json::from_value(openmatic_json.clone()).unwrap();

    // Compare to PROGmatic profile
    let progmatic_profile: ProgmaticProfile = openmatic_profile.clone().try_into().unwrap();
    let mut profile_data = Vec::new();
    encode_progmatic_profile(&mut profile_data, &progmatic_profile).unwrap();
    assert_eq!(profile_data, include_bytes!("data/TestProfile.dat"));
}
