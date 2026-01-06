use std::borrow::Cow;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandHeader {
    pub dir: u8,
    pub cmd: u8,
    pub size: u16,
    /// checksum if `dir` is 0
    ///
    /// value if `dir` is 1
    pub data: u32,
}

impl CommandHeader {
    pub const fn new(cmd: u8, size: u16, data: u32) -> Self {
        Self {
            dir: 0,
            cmd,
            size,
            data,
        }
    }
    // pub const fn to_ne(self) -> Self {
    //     Self {
    //         dir: self.dir,
    //         cmd: self.cmd,
    //         size: u16::from_le(self.size),
    //         data: u32::from_le(self.data),
    //     }
    // }
    pub const fn to_le(self) -> Self {
        Self {
            dir: self.dir,
            cmd: self.cmd,
            size: self.size.to_le(),
            data: self.data.to_le(),
        }
    }
    pub const fn as_bytes(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                (self as *const Self) as *const u8,
                std::mem::size_of::<Self>(),
            )
        }
    }
}

pub struct CommandPacket<'a> {
    /// `header` is in native endian
    header: CommandHeader,
    data: Cow<'a, [u8]>,
}
impl<'a> CommandPacket<'a> {
    pub const SYNC: Self = Self::new_slice(Command::SYNC, &SYNC_DATA);

    pub const fn new_slice(cmd: u8, data: &'a [u8]) -> Self {
        let size = data.len();
        assert!(size <= u16::MAX as usize);

        let header = CommandHeader::new(cmd, size as u16, 0);
        Self {
            header,
            data: Cow::Borrowed(data),
        }
    }

    pub fn write(&self, mut writer: impl std::io::Write) -> std::io::Result<()> {
        if self.header.size as usize != self.data.len() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "command header size {} does not match data size {}",
                    self.header.size,
                    self.data.len()
                ),
            ));
        }
        writer.write_all(self.header.to_le().as_bytes())?;
        writer.write_all(&self.data)?;
        Ok(())
    }
}

#[allow(non_snake_case)]
pub mod Command {
    #![allow(dead_code)]
    pub const FLASH_BEGIN: u8 = 0x02;
    pub const FLASH_DATA: u8 = 0x03;
    pub const FLASH_END: u8 = 0x04;
    pub const MEM_BEGIN: u8 = 0x05;
    pub const MEM_END: u8 = 0x06;
    pub const MEM_DATA: u8 = 0x07;
    pub const SYNC: u8 = 0x08;
    pub const WRITE_REG: u8 = 0x09;
    pub const READ_REG: u8 = 0x0A;
    pub const SPI_SET_PARAMS: u8 = 0x0B;
    pub const SPI_ATTACH: u8 = 0x0D;
    pub const CHANGE_BAUDRATE: u8 = 0x0F;
    pub const FLASH_DEFL_BEGIN: u8 = 0x10;
    pub const FLASH_DEFL_DATA: u8 = 0x11;
    pub const FLASH_DEFL_END: u8 = 0x12;
    pub const SPI_FLASH_MD5: u8 = 0x13;
}

#[rustfmt::skip]
pub const SYNC_DATA: [u8; 36] = [
    0x07, 0x07, 0x12, 0x20,
    0x55, 0x55, 0x55, 0x55,
    0x55, 0x55, 0x55, 0x55,
    0x55, 0x55, 0x55, 0x55,
    0x55, 0x55, 0x55, 0x55,
    0x55, 0x55, 0x55, 0x55,
    0x55, 0x55, 0x55, 0x55,
    0x55, 0x55, 0x55, 0x55,
    0x55, 0x55, 0x55, 0x55,
];
