use crate::progmatic::error::DeviceError;
use hidapi::{HidDevice, HidResult};

pub const PROGMATIC_VENDOR_ID: u16 = 0x16D0;
pub const PROGMATIC_PRODUCT_ID: u16 = 0x0946;
pub const PROGMATIC_PACKET_LENGTH: usize = 64;
pub const PROGMATIC_PROFILE_DATA_LENGTH: usize = 2688;
pub const PROGMATIC_PACKET_HEADER_LENGTH: usize = 2;
pub const PROGMATIC_PAGE_LENGTH: usize = 62;

pub struct ProgmaticDevice {
    hid_device: HidDevice,
}

fn verify_progmatic_packet_checksum(
    buf: &[u8; PROGMATIC_PACKET_LENGTH],
) -> Result<(), DeviceError> {
    let checksum = (buf[(PROGMATIC_PACKET_LENGTH - PROGMATIC_PAGE_LENGTH)..]
        .iter()
        .map(|x| *x as usize)
        .sum::<usize>()
        / PROGMATIC_PAGE_LENGTH) as u8;
    if checksum != buf[1] {
        return Err(DeviceError::ChecksumMismatch {
            checksum: buf[1],
            checksum_data: checksum,
        });
    }
    Ok(())
}

fn calculate_progmatic_page_checksum(buf: &[u8]) -> u8 {
    (buf.iter().map(|x| *x as usize).sum::<usize>() / buf.len()) as u8
}

impl ProgmaticDevice {
    pub fn open() -> HidResult<Self> {
        let api = hidapi::HidApi::new()?;
        let device = api.open(PROGMATIC_VENDOR_ID, PROGMATIC_PRODUCT_ID)?;
        device.set_blocking_mode(true)?;

        Ok(ProgmaticDevice { hid_device: device })
    }

    fn send_packet(&self, packet: &[u8]) -> Result<(), DeviceError> {
        let mut buf = [0u8; PROGMATIC_PACKET_LENGTH + 1];
        buf[0] = 0; // Report ID
        if packet.len() > PROGMATIC_PACKET_LENGTH {
            return Err(DeviceError::SendInvalidPacketLength(packet.len()));
        }
        buf[1..packet.len() + 1].copy_from_slice(packet);

        let n = self.hid_device.write(&buf)?;
        if n != buf.len() {
            Err(DeviceError::Hid(hidapi::HidError::IncompleteSendError {
                sent: n,
                all: buf.len(),
            }))
        } else {
            Ok(())
        }
    }

    fn read_packet(&self) -> Result<[u8; PROGMATIC_PACKET_LENGTH], DeviceError> {
        let mut buf = [0u8; PROGMATIC_PACKET_LENGTH];
        let n = self.hid_device.read(&mut buf)?;
        if n != PROGMATIC_PACKET_LENGTH {
            return Err(DeviceError::UnexpectedPacketLength(n));
        }
        Ok(buf)
    }

    pub fn read_profile_data(&self) -> Result<[u8; PROGMATIC_PROFILE_DATA_LENGTH], DeviceError> {
        let mut incoming_buf = [0u8; PROGMATIC_PROFILE_DATA_LENGTH];

        self.send_packet("ALT_DATEN".as_bytes())?;

        let mut page_index = 0;
        while page_index < 45 {
            // Clear buffer
            let _ = self.read_packet();

            let buf = self.read_packet()?;

            verify_progmatic_packet_checksum(&buf)?;
            if page_index == buf[0] {
                if page_index < 33 {
                    incoming_buf[page_index as usize * PROGMATIC_PAGE_LENGTH
                        ..(page_index as usize + 1) * PROGMATIC_PAGE_LENGTH]
                        .copy_from_slice(&buf[PROGMATIC_PACKET_HEADER_LENGTH..]);
                } else if page_index == 33 {
                    incoming_buf[page_index as usize * PROGMATIC_PAGE_LENGTH
                        ..page_index as usize * PROGMATIC_PAGE_LENGTH + 2]
                        .copy_from_slice(
                            &buf[PROGMATIC_PACKET_HEADER_LENGTH
                                ..PROGMATIC_PACKET_HEADER_LENGTH + 2],
                        );
                } else if page_index < 44 {
                    incoming_buf[(page_index as usize - 1) * PROGMATIC_PAGE_LENGTH + 2
                        ..page_index as usize * PROGMATIC_PAGE_LENGTH + 2]
                        .copy_from_slice(&buf[PROGMATIC_PACKET_HEADER_LENGTH..]);
                } else {
                    // => page_index == 44
                    assert_eq!(page_index, 44); // maybe I'm paranoid
                    incoming_buf[(page_index as usize - 1) * PROGMATIC_PAGE_LENGTH + 2
                        ..(page_index as usize - 1) * PROGMATIC_PAGE_LENGTH + 2 + 20]
                        .copy_from_slice(
                            &buf[PROGMATIC_PACKET_HEADER_LENGTH
                                ..PROGMATIC_PACKET_HEADER_LENGTH + 20],
                        );
                }
                self.send_packet(&[b'O', b'K', page_index])?;
                page_index += 1;
            } else {
                // TODO retry by sending ['N', 'O', page_index]
                return Err(DeviceError::UnexpectedPage {
                    found: buf[0],
                    expected: page_index,
                });
            }
        }

        Ok(incoming_buf)
    }

    pub fn write_profile_data(
        &self,
        data: &[u8; PROGMATIC_PROFILE_DATA_LENGTH],
    ) -> Result<(), DeviceError> {
        self.send_packet("NEU_DATEN".as_bytes())?;

        // Clear buffer
        let _ = self.read_packet()?;

        for page_index in 0..45 {
            let mut buf = [0u8; PROGMATIC_PACKET_LENGTH];

            buf[0] = page_index;
            if page_index < 33 {
                let page = &data[page_index as usize * PROGMATIC_PAGE_LENGTH
                    ..(page_index as usize + 1) * PROGMATIC_PAGE_LENGTH];
                buf[1] = calculate_progmatic_page_checksum(page);
                buf[PROGMATIC_PACKET_HEADER_LENGTH..].copy_from_slice(page);
            } else if page_index == 33 {
                let page = &data[page_index as usize * PROGMATIC_PAGE_LENGTH
                    ..page_index as usize * PROGMATIC_PAGE_LENGTH + 2];
                buf[1] = calculate_progmatic_page_checksum(page);
                buf[PROGMATIC_PACKET_HEADER_LENGTH..PROGMATIC_PACKET_HEADER_LENGTH + 2]
                    .copy_from_slice(page);
            } else if page_index < 44 {
                let page = &data[(page_index as usize - 1) * PROGMATIC_PAGE_LENGTH + 2
                    ..page_index as usize * PROGMATIC_PAGE_LENGTH + 2];
                buf[1] = calculate_progmatic_page_checksum(page);
                buf[PROGMATIC_PACKET_HEADER_LENGTH..].copy_from_slice(page);
            } else {
                assert_eq!(page_index, 44);
                let page = &data[(page_index as usize - 1) * PROGMATIC_PAGE_LENGTH + 2
                    ..(page_index as usize - 1) * PROGMATIC_PAGE_LENGTH + 2 + 20];
                buf[1] = calculate_progmatic_page_checksum(page);
                buf[PROGMATIC_PACKET_HEADER_LENGTH..PROGMATIC_PACKET_HEADER_LENGTH + 20]
                    .copy_from_slice(page);
            }

            self.send_packet(&buf)?;
            self.read_packet()?;
        }

        let buf = self.read_packet()?;
        if &buf[0..4] != b"STOP" {
            return Err(DeviceError::UnexpectedResponse {
                found: buf[0..4].to_vec(),
                expected: b"STOP".to_vec(),
            });
        }
        Ok(())
    }
}
