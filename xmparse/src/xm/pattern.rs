use std::io;

use byteorder::{LittleEndian, ReadBytesExt};

use crate::{util::ReaderExt, xm::note::Note};

use ndarray::Array2;
/// How big the "header" part of the pattern is
/// (each statically-sized field up to and including `data_size`)
const PATTERN_HEADER_SIZE: usize = 9;

#[derive(Debug)]
pub struct Pattern {
    /// Size of the pattern header (everything except `data`), typically 9.
    pub header_length: u32,
    /// Unused, should always be 0
    pub _packing: u8,
    /// Number of rows in the pattern
    pub rows: u16,
    /// Size of the data in bytes.
    /// If zero, this is empty and we need to init
    /// data ourselves.
    pub data_size: u16,

    /// Overhead data, i.e. stuff existing between the pattern header & pattern data.
    /// Probably empty.
    pub overhead: Vec<u8>,

    /// The actual packed pattern data
    // pub(crate) packed_data: Vec<u8>,

    /// The unpacked & parsed note data.
    pub notes: Array2<Note>,
}

impl Pattern {
    pub fn standard(channels: u16) -> Self {
        let data_size = 64 * channels;
        let packed_data = vec![0x80; data_size.into()];
        let (notes, r) = read_notes(packed_data.as_slice(), channels, 64).unwrap();
        assert!(r.is_empty());
        Self {
            header_length: 9,
            _packing: 0,
            rows: 64,
            data_size,
            overhead: Vec::new(),
            notes,
        }
    }

    pub fn from_reader(mut r: &[u8], channels: u16) -> io::Result<(Self, &[u8])> {
        let header_length = r.read_u32::<LittleEndian>()?;
        let _packing = r.read_u8()?;
        let rows = r.read_u16::<LittleEndian>()?;
        let data_size = r.read_u16::<LittleEndian>()?;
        if data_size == 0 {
            return Ok((Pattern::standard(channels), r));
        }

        let overhead_size = usize::try_from(header_length).unwrap() - PATTERN_HEADER_SIZE;
        let overhead = if overhead_size != 0 {
            r.read_to_vec(overhead_size)?
        } else {
            Vec::new()
        };

        let (notes, r) = read_notes(r, channels, rows)?;

        Ok((
            Self {
                header_length,
                _packing,
                rows,
                data_size,
                overhead,
                notes,
            },
            r,
        ))
    }
}

pub(crate) fn read_patterns(
    mut r: &[u8],
    patterns: u16,
    channels: u16,
) -> io::Result<(Vec<Pattern>, &[u8])> {
    let mut pats = Vec::with_capacity(patterns.into());
    for _ in 0..patterns {
        let pat;
        (pat, r) = Pattern::from_reader(r, channels)?;
        pats.push(pat);
    }
    Ok((pats, r))
}

pub(crate) fn read_notes(
    mut r: &[u8],
    channels: u16,
    rows: u16,
) -> io::Result<(Array2<Note>, &[u8])> {
    let shape: (usize, usize) = (rows.into(), channels.into());
    let total_notes = shape.0 * shape.1;
    let mut v = Vec::with_capacity(total_notes);
    for _ in 0..total_notes {
        let note;
        (note, r) = Note::from_reader(r)?;
        v.push(note);
    }
    let arr = Array2::from_shape_vec(shape, v).unwrap();
    Ok((arr, r))
}
