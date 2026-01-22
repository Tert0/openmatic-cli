use crate::error::{RoomNameError, TemperatureError};
use crate::error::{TemperatureOffsetError, TimeError};
use std::io;
use std::string::FromUtf16Error;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DecodeError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    InvalidUTF16(#[from] FromUtf16Error),
    #[error("found unexpected bytes {found:?} while parsing profile data (expected {expected:?})")]
    ProfileDataUnexpectedBytes { found: Vec<u8>, expected: Vec<u8> },
    #[error("found invalid child lock state {0} while parsing profile data (expected 2 or 6)")]
    ProfileDataInvalidChildLockState(u8),
    #[error(transparent)]
    InvalidTimeOrDate(#[from] time::error::ComponentRange),
    #[error(transparent)]
    InvalidTime(#[from] TimeError),
    #[error(transparent)]
    InvalidRoomName(#[from] RoomNameError),
    #[error(transparent)]
    InvalidTemperature(#[from] TemperatureError),
    #[error(transparent)]
    InvalidTemperatureOffset(#[from] TemperatureOffsetError),
}

#[derive(Error, Debug)]
pub enum EncodeError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("room name {0:?} is too long (must be <= 32 chars)")]
    RoomNameTooLong(String),
    #[error("utf16 representation of room name with padding {0:?} must be 64 bytes long")]
    RoomNameUTF16InvalidLength(String),
}
