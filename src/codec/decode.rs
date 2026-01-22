use crate::codec::error::DecodeError;
use crate::codec::{
    ProgmaticProfile, ProgmaticRoom, ProgmaticRoomSettings, ProgmaticVacation, Time, TimeInterval,
};
use crate::common::{RoomName, Temperature, TemperatureOffset};
use crate::datetime::DateTime;
use std::io::Read;

fn expect_bytes(got: &[u8], expect: &[u8]) -> Result<(), DecodeError> {
    if got == expect {
        return Ok(());
    }
    Err(DecodeError::ProfileDataUnexpectedBytes {
        found: got.to_vec(),
        expected: expect.to_vec(),
    })
}

pub fn decode_progmatic_profile<R: Read>(mut reader: R) -> Result<ProgmaticProfile, DecodeError> {
    // Check magic bytes
    let mut buf = [0u8; 4];
    reader.read_exact(&mut buf)?;
    expect_bytes(&buf, "ETDF".as_bytes())?;

    // Check zero bytes
    let mut buf = [0u8; 12];
    reader.read_exact(&mut buf)?;
    expect_bytes(&buf, &[0u8; 12])?;

    // Read room numbers
    let mut buf = [0u8; 10];
    reader.read_exact(&mut buf)?;
    let room_numbers = buf;

    // Check zero bytes
    let mut buf = [0u8; 6];
    reader.read_exact(&mut buf)?;
    expect_bytes(&buf, &[0u8; 6])?;

    // Read unknown revision(?) byte
    let mut buf = [0u8; 1];
    reader.read_exact(&mut buf)?;
    let revision = buf[0];

    // Check zero byte
    let mut buf = [0u8; 1];
    reader.read_exact(&mut buf)?;
    expect_bytes(&buf, &[0u8; 1])?;

    // Read date and time
    let mut buf = [0u8; 5];
    reader.read_exact(&mut buf)?;
    let [minute, hour, day, month, year] = buf;
    let datetime = DateTime::new(
        time::Time::from_hms(hour, minute, 0)?,
        time::Date::from_calendar_date(year as i32 + 2000, month.try_into()?, day)?,
    );

    // Check zero bytes
    let mut buf = [0u8; 9];
    reader.read_exact(&mut buf)?;
    expect_bytes(&buf, &[0u8; 9])?;

    let mut room_settings = [const { None }; 10];
    for i in 0..10 {
        if room_numbers[i] != 0 {
            let mut time_intervals_per_day = [const { [const { None }; 4] }; 7];
            for time_intervals in &mut time_intervals_per_day {
                for time_interval in time_intervals {
                    let mut buf = [0u8; 4];
                    reader.read_exact(&mut buf)?;

                    if buf[0] != 128 && buf[2] != 128 {
                        let [start_minute, start_hour, end_minute, end_hour] = buf;
                        *time_interval = Some(TimeInterval::new(
                            Time::from_hm(start_hour, start_minute)?,
                            Time::from_hm(end_hour, end_minute)?,
                        ));
                    }
                }
            }

            let mut vacations = [const { None }; 8];
            for vacation in &mut vacations {
                let mut buf = [0u8; 9];
                reader.read_exact(&mut buf)?;

                if buf[0] != 128 {
                    let start = DateTime::new(
                        time::Time::from_hms(buf[0], 0, 0)?,
                        time::Date::from_calendar_date(
                            buf[3] as i32 + 2000,
                            buf[2].try_into()?,
                            buf[1],
                        )?,
                    );

                    let end = DateTime::new(
                        time::Time::from_hms(buf[4], 0, 0)?,
                        time::Date::from_calendar_date(
                            buf[7] as i32 + 2000,
                            buf[6].try_into()?,
                            buf[5],
                        )?,
                    );

                    let temperature = Temperature::from_raw(buf[8])?;

                    *vacation = Some(ProgmaticVacation {
                        start,
                        end,
                        temperature,
                    });
                }
            }

            let mut buf = [0u8; 1];
            reader.read_exact(&mut buf)?;
            let child_lock = match buf[0] {
                2 => false,
                6 => true,
                value => return Err(DecodeError::ProfileDataInvalidChildLockState(value)),
            };

            let mut buf = [0u8; 1];
            reader.read_exact(&mut buf)?;
            let temperature_low = Temperature::from_raw(buf[0])?;

            let mut buf = [0u8; 1];
            reader.read_exact(&mut buf)?;
            let temperature_high = Temperature::from_raw(buf[0])?;

            let mut buf = [0u8; 1];
            reader.read_exact(&mut buf)?;
            expect_bytes(&buf, &[15])?;

            let mut buf = [0u8; 2];
            reader.read_exact(&mut buf)?;
            let temperature_offset = TemperatureOffset::from_raw(buf[1] as i8)?;

            let mut buf = [0u8; 10];
            reader.read_exact(&mut buf)?;
            expect_bytes(&buf, &[0u8; 10])?;

            room_settings[i] = Some(ProgmaticRoomSettings {
                time_intervals_per_day,
                vacations,
                child_lock,
                temperature_low,
                temperature_high,
                temperature_offset,
            });
        } else {
            // Skip empty room
            reader.read_exact(&mut [0u8; 200])?;
        }
    }

    let mut rooms = [const { None }; 10];

    for i in 0..10 {
        let mut buf = [0u8; 64];
        reader.read_exact(&mut buf)?;
        let room_name = String::from_utf16le(&buf)?;
        let room_name = room_name.trim_end_matches('#');

        if let Some(room_settings) = room_settings[i].take() {
            rooms[i] = Some(ProgmaticRoom {
                name: RoomName::try_from(room_name.to_string())?,
                settings: room_settings,
            });
        }
    }

    Ok(ProgmaticProfile {
        datetime,
        revision,
        rooms,
    })
}
