use crate::codec::error::EncodeError;
use crate::codec::{ProgmaticProfile, ProgmaticRoomSettings};
use crate::common::{Temperature, TemperatureOffset};
use std::io::Write;
use std::string::ToString;

pub const PROGMATIC_EMPTY_ROOM_NAME: &str = "###empty";
const PROGMATIC_EMPTY_ROOM_SETTINGS: &ProgmaticRoomSettings = &ProgmaticRoomSettings {
    time_intervals_per_day: [const { [const { None }; 4] }; 7],
    vacations: [const { None }; 8],
    child_lock: false,
    temperature_low: Temperature::from_value_unchecked(0.0),
    temperature_high: Temperature::from_value_unchecked(0.0),
    temperature_offset: TemperatureOffset::from_value_unchecked(0.0),
};

pub fn encode_progmatic_profile<W: Write>(
    mut writer: W,
    progmatic_profile: &ProgmaticProfile,
) -> Result<(), EncodeError> {
    // Magic Bytes
    writer.write_all("ETDF".as_bytes())?;

    // Zeros
    writer.write_all(&[0u8; 12])?;

    // Room numbers
    let mut room_numbers = [0u8; 10];
    for (i, room) in progmatic_profile.rooms.iter().enumerate() {
        room_numbers[i] = if room.is_some() { i as u8 + 1 } else { 0 };
    }
    writer.write_all(&room_numbers)?;

    // Zeros
    writer.write_all(&[0u8; 6])?;

    // Revision byte
    writer.write_all(&[progmatic_profile.revision])?;

    // Zero byte
    writer.write_all(&[0])?;

    // Date and time
    writer.write_all(&[
        progmatic_profile.datetime.minute(),
        progmatic_profile.datetime.hour(),
        progmatic_profile.datetime.day(),
        progmatic_profile.datetime.month(),
        (progmatic_profile.datetime.year() - 2000) as u8,
    ])?;

    // Zeros
    writer.write_all(&[0u8; 9])?;

    // Rooms
    for room in &progmatic_profile.rooms {
        let room_settings = match room.as_ref() {
            Some(room) => &room.settings,
            None => PROGMATIC_EMPTY_ROOM_SETTINGS,
        };

        // Time intervals
        for time_intervals in &room_settings.time_intervals_per_day {
            for time_interval in time_intervals {
                if let Some(time_interval) = time_interval {
                    writer.write_all(&[
                        time_interval.start().minute(),
                        time_interval.start().hour(),
                        time_interval.end().minute(),
                        time_interval.end().hour(),
                    ])?;
                } else {
                    writer.write_all(&[128, 0, 128, 0])?;
                }
            }
        }

        // Vacations
        for vacation in &room_settings.vacations {
            if let Some(vacation) = vacation {
                writer.write_all(&[
                    vacation.start.hour(),
                    vacation.start.day(),
                    vacation.start.month(),
                    (vacation.start.year() - 2000) as u8,
                    vacation.end.hour(),
                    vacation.end.day(),
                    vacation.end.month(),
                    (vacation.end.year() - 2000) as u8,
                    vacation.temperature.into_raw(),
                ])?;
            } else {
                writer.write_all(&[
                    128,
                    1,
                    1,
                    (255 - 2000) as u8,
                    128,
                    1,
                    1,
                    (255 - 2000) as u8,
                    30,
                ])?;
            }
        }

        // Child lock
        writer.write_all(&[match (room, room_settings.child_lock) {
            (Some(_), true) => 6,
            (Some(_), false) => 2,
            (None, _) => 0,
        }])?;

        // Temperatures
        writer.write_all(&[
            room_settings.temperature_low.into_raw(),
            room_settings.temperature_high.into_raw(),
        ])?;

        writer.write_all(&[15])?;

        // Temperature offset
        let temperature_offset_value: f32 = room_settings.temperature_offset.into();
        writer.write_all(&[
            if temperature_offset_value < 0.0 {
                2
            } else {
                room_settings.temperature_offset.into_raw() as u8
            },
            room_settings.temperature_offset.into_raw() as u8,
        ])?;

        // Zeros
        writer.write_all(&[0u8; 10])?;
    }

    // Room names
    for room in &progmatic_profile.rooms {
        let mut room_name = room
            .as_ref()
            .map_or(PROGMATIC_EMPTY_ROOM_NAME.to_string(), |room| {
                room.name.clone().into()
            });

        let room_name_len = room_name.chars().map(char::len_utf16).sum::<usize>();

        // enforced by RoomName checks
        assert!(room_name_len <= 32);

        for _ in 0..(32 - room_name_len) {
            room_name.push('#');
        }

        let room_name_raw: Vec<u8> = room_name
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();

        // Room names get padded to a length of 32 16-bit code units => 64 bytes
        assert_eq!(room_name_raw.len(), 64);
        writer.write_all(&room_name_raw)?;
    }

    Ok(())
}
