use std::io;

use bstr::BStr;
use byteorder::{LittleEndian, ReadBytesExt};

use crate::util::ReaderExt;

mod data;
mod format;

pub use data::SampleData;
pub use format::{LoopMode, SampleDepth};

#[derive(Debug)]
pub struct Sample {
    pub header: SampleHeader,
    pub data: SampleData,
}

impl Sample {
    pub fn name(&self) -> &BStr {
        self.header.name()
    }
}

pub struct SampleHeader {
    /// The sample length.
    pub length: u32,
    /// Loop start.
    pub loop_start: u32,
    /// Loop end.
    pub loop_end: u32,
    /// Sample volume.
    pub volume: u8,
    /// Fine-tuning of the sample.
    pub finetune: i8,
    /// Contains the sample depth & looping mode.
    /// Bits 0 and 1 represent loop mode,
    /// Bit 4 represents if this is an 8-bit or 16-bit sample.
    pub ty: u8,
    /// Sample panning.
    pub panning: u8,
    /// Relative note number.
    pub rel_note: i8,
    /// Sample encoding format.
    /// A value of `0xAD` means ADPCM compression is used, a value
    /// of `0x00` means regular delta-packing is used.
    ///
    /// Technically, this is a reserved byte to store the length of the
    /// name as a Pascal string, but nobody uses it that way, so it got re-purposed.
    pub format: u8,
    /// The name of the sample.
    pub name: [u8; 22],
}

impl std::fmt::Debug for SampleHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SampleHeader")
            .field("length", &self.length)
            .field("loop_start", &self.loop_start)
            .field("loop_end", &self.loop_end)
            .field("volume", &self.volume)
            .field("finetune", &self.finetune)
            .field("ty", &self.ty)
            .field("panning", &self.panning)
            .field("rel_note", &self.rel_note)
            .field("format", &self.format)
            .field("name", &BStr::new(&self.name))
            .finish()
    }
}

impl SampleHeader {
    pub fn from_reader(mut r: &[u8]) -> io::Result<(Self, &[u8])> {
        let header = Self {
            length: r.read_u32::<LittleEndian>()?,
            loop_start: r.read_u32::<LittleEndian>()?,
            loop_end: r.read_u32::<LittleEndian>()?,
            volume: r.read_u8()?,
            finetune: r.read_i8()?,
            ty: r.read_u8()?,
            panning: r.read_u8()?,
            rel_note: r.read_i8()?,
            format: r.read_u8()?,
            name: r.read_to_array()?,
        };
        Ok((header, r))
    }

    /// Gets the loop mode for this sample.
    pub const fn loop_mode(&self) -> LoopMode {
        match LoopMode::try_from_ty(self.ty) {
            Some(l) => l,
            None => panic!("Invalid loop type bitpattern."),
        }
    }

    /// Gets the sample depth of this sample.
    pub const fn sample_depth(&self) -> SampleDepth {
        SampleDepth::from_ty(self.ty)
    }

    /// Returns whether the sample data is ADPCM-encoded.
    pub const fn is_adpcm(&self) -> bool {
        // We can't compare SampleDepths in const, so instead check the bitflag (0x10) directly
        self.format == 0xAD && self.ty & 0x10 == 0
    }

    pub fn name(&self) -> &BStr {
        BStr::new(&self.name)
    }
}
