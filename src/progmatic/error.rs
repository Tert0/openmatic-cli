use crate::progmatic::device::PROGMATIC_PACKET_LENGTH;
use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DeviceError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Hid(#[from] hidapi::HidError),
    #[error("failed to send packet of invalid length {0} (expected <= {max})", max = PROGMATIC_PACKET_LENGTH)]
    SendInvalidPacketLength(usize),
    #[error("got packet of invalid length {0} (expected {PROGMATIC_PACKET_LENGTH})")]
    UnexpectedPacketLength(usize),
    #[error("got unexpected response {found:?} (expected {expected:?})")]
    UnexpectedResponse { found: Vec<u8>, expected: Vec<u8> },
    #[error(
        "packet checksum {checksum} mismatches calculated checksum of the data {checksum_data}"
    )]
    ChecksumMismatch { checksum: u8, checksum_data: u8 },
    #[error("got unexpected page index {found} (expected {expected})")]
    UnexpectedPage { found: u8, expected: u8 },
}
