use std::io;

pub mod header;
pub mod instrument;
pub mod note;
pub mod pattern;
pub mod pitches;
pub mod sample;

use bstr::ByteSlice;
use header::Header;
use pattern::Pattern;

use crate::xm::instrument::Instrument;

#[derive(Debug)]
pub struct Xm {
    /// Header data.
    pub header: Header,
    /// Pattern data.
    pub pats: Vec<Pattern>,
    /// Instrument data, including samples.
    pub insts: Vec<Instrument>,
}

impl Xm {
    pub fn parse(file_data: &[u8]) -> io::Result<Xm> {
        let mut data = file_data;

        // Header
        let header;
        (header, _) = Header::from_bytes(data)?;
        let pattern_start = header::METADATA_SIZE + usize::try_from(header.header_size)
        .expect("You're running this on 16-bit hardware, AND somehow got given a stupidly big header size. WTF?");

        // Patterns
        data = &file_data[pattern_start..];
        let patterns;
        (patterns, data) = pattern::read_patterns(data, header.patterns, header.channels)?;

        let instruments;
        (instruments, _) = instrument::read_instruments(data, header.instruments.into())?;

        Ok(Xm {
            header,
            pats: patterns,
            insts: instruments,
        })
    }

    /// Gets the name of this XM module, trimmed of leading/trailing spaces and nulls, as a str.
    pub fn name(&self) -> &str {
        match self
            .header
            .name
            .trim_with(|b| b == ' ' || b == '\x00')
            .to_str()
        {
            Ok(s) => s,
            Err(_) => "<non-utf8 name>",
        }
    }
}
