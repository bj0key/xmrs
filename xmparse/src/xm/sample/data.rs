use std::io::{self, ErrorKind, Read};

use super::{SampleDepth, SampleHeader};

#[derive(Debug)]
// #[repr(transparent)]
pub enum SampleData {
    I8s(Vec<i8>),
    I16s(Vec<i16>),
}

impl Default for SampleData {
    fn default() -> Self {
        Self::I8s(Vec::new())
    }
}

impl SampleData {
    pub fn from_reader<'a>(buf: &'a [u8], header: &SampleHeader) -> io::Result<(Self, &'a [u8])> {
        let len = header
            .length
            .try_into()
            .expect("Sample too big for 16-bit arch");

        if header.is_adpcm() {
            decode_adpcm(buf, len)
        } else {
            match header.sample_depth() {
                SampleDepth::Eight => decode_deltas_i8(buf, len),
                SampleDepth::Sixteen => decode_deltas_i16(buf, len),
            }
        }
        .ok_or_else(|| ErrorKind::UnexpectedEof.into())
    }

    /// Gets the total number of samples in the sample data.
    /// Note that this is different from the size of the sample in bytes.
    pub fn len(&self) -> usize {
        match self {
            SampleData::I8s(items) => items.len(),
            SampleData::I16s(items) => items.len(),
        }
    }
}

pub fn decode_deltas_i8(data: &[u8], len: usize) -> Option<(SampleData, &[u8])> {
    let (buf, remainder) = data.split_at_checked(len)?;

    let buf: &[i8] = unsafe {
        // SAFETY: u8s have the exact same size & representation as i8s
        std::slice::from_raw_parts(buf.as_ptr().cast(), buf.len())
    };

    let mut vec = buf.to_vec();

    let mut old: i8 = 0;
    for d in &mut vec {
        old = old.wrapping_add(*d);
        *d = old;
    }

    Some((SampleData::I8s(vec), remainder))
}

pub fn decode_deltas_i16(data: &[u8], len: usize) -> Option<(SampleData, &[u8])> {
    let (mut buf, remainder) = data.split_at_checked(len)?;

    // Alignment means we can't reinterpret the slice as i16s,
    // but we CAN make a Vec<i16> and turn that into a &[u8]
    let mut out = vec![0i16; len / 2];
    unsafe {
        // SAFETY: we're strictly going down in alignment,
        let vec_as_buf: &mut [u8] =
            std::slice::from_raw_parts_mut(out.as_mut_ptr().cast(), out.len() * 2);
        buf.read_exact(vec_as_buf).ok()?
    }

    let mut old: i16 = 0;
    for d in &mut out {
        old = old.wrapping_add(*d);
        *d = old;
    }

    Some((SampleData::I16s(out), remainder))
}

fn decode_adpcm(buf: &[u8], len: usize) -> Option<(SampleData, &[u8])> {
    let table: [_; 16] = buf[..16].as_array()?.map(|x| x.cast_signed());

    let size = (len + 1) / 2;
    let (idxs, remainder) = buf[16..].split_at_checked(size)?;

    let mut out = Vec::with_capacity(len);

    let mut old = 0;
    for idx in idxs.iter().map(|x| *x as usize) {
        old += table[idx];
        out.push(old)
    }

    Some((SampleData::I8s(out), remainder))
}
