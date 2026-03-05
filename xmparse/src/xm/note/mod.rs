use std::{
    fmt::{Debug, Display},
    io,
};

use byteorder::ReadBytesExt;

#[derive(Debug, Default)]
pub struct Note {
    pub pitch: Pitch,
    pub instrument: u8,
    pub volume_column: u8,
    pub effect: u8,
    pub effect_param: u8,
}

impl Note {
    pub fn from_reader(mut r: &[u8]) -> io::Result<(Self, &[u8])> {
        let pitch_or_packing = r.read_u8()?;
        if pitch_or_packing & 0x80 != 0 {
            Self::read_note_packed(r, pitch_or_packing)
        } else {
            Self::read_note_unpacked(r, pitch_or_packing)
        }
    }

    /// Reads in a packed note, as signified by the packing format byte.
    fn read_note_packed(mut r: &[u8], packing: u8) -> io::Result<(Self, &[u8])> {
        let mut note = Note::default();
        // least significant bytes signify which values are actually present
        if packing & 0x01 != 0 {
            note.pitch = Pitch(r.read_u8()?);
        }
        if packing & 0x02 != 0 {
            note.instrument = r.read_u8()?;
        }
        if packing & 0x04 != 0 {
            note.volume_column = r.read_u8()?;
        }
        if packing & 0x08 != 0 {
            note.effect = r.read_u8()?;
        }
        if packing & 0x10 != 0 {
            note.effect_param = r.read_u8()?;
        }
        Ok((note, r))
    }

    /// Reads in an uncompressed note.
    ///
    /// The `note` value (the "pitch" but not really) was already read to know if this
    /// was packed or not, so its passed as a param rather than read from the stream.
    fn read_note_unpacked(mut r: &[u8], pitch: u8) -> io::Result<(Self, &[u8])> {
        let note = Note {
            pitch: Pitch(pitch),
            instrument: r.read_u8()?,
            volume_column: r.read_u8()?,
            effect: r.read_u8()?,
            effect_param: r.read_u8()?,
        };
        Ok((note, r))
    }
}

// big ol' hardcoded table of stringified pitch names
const PITCH_NAMES: [&'static str; 97] = [
    "???", "C-1", "C#1", "D-1", "D#1", "E-1", "F-1", "F#1", "G-1", "G#1", "A-1", "A#1", "B-1",
    "C-2", "C#2", "D-2", "D#2", "E-2", "F-2", "F#2", "G-2", "G#2", "A-2", "A#2", "B-2", "C-3",
    "C#3", "D-3", "D#3", "E-3", "F-3", "F#3", "G-3", "G#3", "A-3", "A#3", "B-3", "C-4", "C#4",
    "D-4", "D#4", "E-4", "F-4", "F#4", "G-4", "G#4", "A-4", "A#4", "B-4", "C-5", "C#5", "D-5",
    "D#5", "E-5", "F-5", "F#5", "G-5", "G#5", "A-5", "A#5", "B-5", "C-6", "C#6", "D-6", "D#6",
    "E-6", "F-6", "F#6", "G-6", "G#6", "A-6", "A#6", "B-6", "C-7", "C#7", "D-7", "D#7", "E-7",
    "F-7", "F#7", "G-7", "G#7", "A-7", "A#7", "B-7", "C-8", "C#8", "D-8", "D#8", "E-8", "F-8",
    "F#8", "G-8", "G#8", "A-8", "A#8", "B-8",
];

#[repr(transparent)]
#[derive(Default, Clone, Copy, PartialEq, PartialOrd)]
pub struct Pitch(pub u8);

impl Pitch {
    pub fn name(self) -> &'static str {
        match self.0 {
            0 => "...",
            1..97 => PITCH_NAMES[usize::from(self.0 - 1)],
            97 => "===",
            _ => "???",
        }
    }
}

impl Display for Pitch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl Debug for Pitch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Pitch").field(&self.name()).finish()
    }
}

#[repr(transparent)]
#[derive(Default, Clone, Copy, PartialEq, PartialOrd)]
pub struct VolumeColumn(pub u8);

impl VolumeColumn {
    pub fn command(self) -> u8 {
        match self.0 & 0xF0 {
            0x00 => b' ', // no nothing
            0x10 | 0x20 | 0x30 | 0x40 | 0x50 => b'V',
            0x60 => b'D',
            0x70 => b'C',
            0x80 => b'B',
            0x90 => b'A',
            0xA0 => b'U',
            0xB0 => b'H',
            0xC0 => b'P',
            0xD0 => b'L',
            0xE0 => b'R',
            0xF0 => b'G',
            _ => unreachable!(),
        }
    }
}
