use std::io;

use bstr::BStr;
use byteorder::{LittleEndian, ReadBytesExt};

use crate::util::ReaderExt;

#[repr(transparent)]
pub struct Version(u16);
impl std::fmt::Debug for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [minor, major] = self.0.to_le_bytes();
        write!(f, "{major}.{minor}")
    }
}

/// The size in bytes of the "metadata" section of the header, i.e. everything up to the version.
/// Useful because this plus `header_size` is the only reliable way of finding where the first
/// pattern starts.
pub const METADATA_SIZE: usize = 17 + 20 + 1 + 20 + 2;

pub struct Header {
    /// ID text of the file. Should just be `"Extended Module: "`.
    pub id: [u8; 17],
    /// The name of this module file.
    pub name: [u8; 20],
    /// Magic value, should be 0x1A.
    pub magic: u8,
    /// Tracker used to make this file.
    pub tracker: [u8; 20],
    /// Tracker version, (MSB,LSB) = (major, minor) ver, probably v1.4
    pub version: Version,
    /// Size of the (remainder of the) header, typically 276 bytes, could be shorter
    /// if reading a stripped file.
    pub header_size: u32,
    /// The length of the song in terms of patterns. Should be between 1-256 inclusive.
    pub song_length: u16,
    /// Where the song should continue once we reach the end of it, AKA where to loop from.
    /// A common practice to prevent looping is just to loop an empty pattern at the end.
    /// If invalid (>= song_length), treat it as a 0
    pub restart_pos: u16,
    /// Number of mixing channels to use.
    pub channels: u16,
    /// The number of patterns that are in the file.
    pub patterns: u16,
    /// The number of instruments that are in the file.
    pub instruments: u16,
    /// Flags field - only the LSB is used, signifying which frequency table to use.
    pub flags: u16,
    /// Starting tempo.
    pub tempo: u16,
    /// Starting BPM.
    pub bpm: u16,
    /// The pattern order table.
    pub pattern_table: [u8; 256],
}

impl std::fmt::Debug for Header {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Header")
            .field("id", &BStr::new(&self.id))
            .field("name", &BStr::new(&self.name))
            .field("magic", &self.magic)
            .field("tracker", &BStr::new(&self.tracker))
            .field("version", &self.version)
            .field("header_size", &self.header_size)
            .field("song_length", &self.song_length)
            .field("restart_pos", &self.restart_pos)
            .field("channels", &self.channels)
            .field("patterns", &self.patterns)
            .field("instruments", &self.instruments)
            .field("flags", &self.flags)
            .field("tempo", &self.tempo)
            .field("bpm", &self.bpm)
            .finish_non_exhaustive()
        // .field("pattern_table", &self.pattern_table)
        // .finish()
    }
}

impl Header {
    pub fn from_bytes(mut buf: &[u8]) -> io::Result<(Self, &[u8])> {
        let id = buf.read_to_array()?;
        let name = buf.read_to_array()?;
        let magic = buf.read_u8()?;
        let tracker = buf.read_to_array()?;
        let version = buf.read_u16::<LittleEndian>()?;
        let header_size = buf.read_u32::<LittleEndian>()?;
        let song_length = buf.read_u16::<LittleEndian>()?;
        let restart_pos: u16 = buf.read_u16::<LittleEndian>()?;
        let channels: u16 = buf.read_u16::<LittleEndian>()?;
        let patterns: u16 = buf.read_u16::<LittleEndian>()?;
        let instruments: u16 = buf.read_u16::<LittleEndian>()?;
        let flags: u16 = buf.read_u16::<LittleEndian>()?;
        let tempo: u16 = buf.read_u16::<LittleEndian>()?;
        let bpm: u16 = buf.read_u16::<LittleEndian>()?;
        let pattern_table = buf.read_to_array()?;

        Ok((
            Self {
                id,
                name,
                magic,
                tracker,
                version: Version(version),
                header_size,
                song_length,
                restart_pos,
                channels,
                patterns,
                instruments,
                flags,
                tempo,
                bpm,
                pattern_table,
            },
            buf,
        ))
    }
}
