use std::{io, mem::MaybeUninit};

use bstr::BStr;
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Read;

use crate::xm::sample::{Sample, SampleData, SampleHeader};

const MAX_HEADER_SIZE: u32 = 263;

pub struct InstHeader {
    /// Instrument header size, in bytes.
    /// Standard minimal value is 29, stripped minimal is 4.
    pub inst_header_size: u32,
    /// Name of the instrument, either space-padded or zero-padded.
    pub name: [u8; 22],
    /// ALmost always 0, meaningless
    pub _ty: u8,
    /// The number of samples that this instrument contains.
    /// If this is `0`, then the remaining fields
    /// are/were not present in the file data.
    pub n_samples: u16,

    /// Size of the sample header.
    pub sample_header_size: u32,

    /// Sample keymap assignments,
    /// i.e. what sample each key should play.
    pub keymap: [u8; 96],
    /// Points for volume envelope.
    // vol_env: [u8; 48],
    pub vol_env: [EnvelopePoint; 12],
    /// Points for panning envelope.
    // pan_env: [u8; 48],
    pub pan_env: [EnvelopePoint; 12],

    /// Number of volume points.
    pub vol_points: u8,
    /// Number of panning points.
    pub pan_points: u8,

    /// Volume sustain point
    pub vol_sus: u8,
    /// Volume loop start point
    pub vol_start: u8,
    /// Volume loop end point
    pub vol_end: u8,

    /// Panning sustain point
    pub pan_sus: u8,
    /// Panning loop start point
    pub pan_start: u8,
    /// Panning loop end point
    pub pan_end: u8,

    /// Volume type bitpattern (bit 0 = On, 1 = Sustain, 2 = Loop)
    pub vol_ty: u8,
    /// Panning type bitpattern (bit 0 = On, 1 = Sustain, 2 = Loop)
    pub pan_ty: u8,

    /// Vibrato type.
    pub vib_ty: u8,
    /// Vibrato sweep.
    pub vib_sweep: u8,
    /// Vibrato depth.
    pub vib_depth: u8,
    /// Vibrato rate.
    pub vib_rate: u8,

    /// Volume fadeout.
    pub fadeout: u16,
}

impl std::fmt::Debug for InstHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InstHeader")
            .field("inst_header_size", &self.inst_header_size)
            .field("name", &BStr::new(&self.name))
            .field("_ty", &self._ty)
            .field("n_samples", &self.n_samples)
            .field("sample_header_size", &self.sample_header_size)
            // .field("keymap", &self.keymap) // TOO BIG AND ANNOYING!
            // .field("vol_env", &self.vol_env)
            // .field("pan_env", &self.pan_env)
            .field("vol_points", &self.vol_points)
            .field("pan_points", &self.pan_points)
            .field("vol_sus", &self.vol_sus)
            .field("vol_start", &self.vol_start)
            .field("vol_end", &self.vol_end)
            .field("pan_sus", &self.pan_sus)
            .field("pan_start", &self.pan_start)
            .field("pan_end", &self.pan_end)
            .field("vol_ty", &self.vol_ty)
            .field("pan_ty", &self.pan_ty)
            .field("vib_ty", &self.vib_ty)
            .field("vib_sweep", &self.vib_sweep)
            .field("vib_depth", &self.vib_depth)
            .field("vib_rate", &self.vib_rate)
            .field("fadeout", &self.fadeout)
            .finish_non_exhaustive()
    }
}

impl Default for InstHeader {
    fn default() -> Self {
        // SAFETY: the header is entirely made of ints (or structs only made of ints),
        // every field is valid when zeroed
        unsafe { MaybeUninit::zeroed().assume_init() }
    }
}

impl InstHeader {
    pub fn parse(buf: &[u8]) -> io::Result<(Self, &[u8])> {
        // let original_buf = buf;
        let header_size = {
            let mut tmp = buf;
            let size = tmp.read_u32::<LittleEndian>()?;

            // Apparently sometimes this is set to 0 to mean the full header size (263 bytes)
            if size == 0 || size > MAX_HEADER_SIZE {
                MAX_HEADER_SIZE
            } else {
                size
            }
        };

        // It's easiest to handle not reading too much from the buffer by simply splitting it,
        // with header_buf being the data we're allowed to read for this header, and
        // remainder being the consumed buffer we're gonna return

        let (header_buf, remainder) = buf.split_at(header_size.try_into().unwrap());

        // Simplest way to handle when the header buffer runs out of data is just to chain it
        // with a `repeat(0)`, so reads once the buffer is empty will just keep returning zeroes
        let mut header_buf = header_buf[4..].chain(io::repeat(0));

        let mut header = InstHeader::default();

        header.inst_header_size = header_size;
        header_buf.read_exact(&mut header.name)?;

        header._ty = header_buf.read_u8()?;

        header.n_samples = header_buf.read_u16::<LittleEndian>()?;

        header.sample_header_size = header_buf.read_u32::<LittleEndian>()?;
        header_buf.read_exact(&mut header.keymap)?;

        read_to_envelope(header_buf.by_ref(), &mut header.vol_env)?;
        read_to_envelope(header_buf.by_ref(), &mut header.pan_env)?;

        header.vol_points = header_buf.read_u8()?;
        header.pan_points = header_buf.read_u8()?;
        header.vol_sus = header_buf.read_u8()?;
        header.vol_start = header_buf.read_u8()?;
        header.vol_end = header_buf.read_u8()?;
        header.pan_sus = header_buf.read_u8()?;
        header.pan_start = header_buf.read_u8()?;
        header.pan_end = header_buf.read_u8()?;
        header.vol_ty = header_buf.read_u8()?;
        header.pan_ty = header_buf.read_u8()?;
        header.vib_ty = header_buf.read_u8()?;
        header.vib_sweep = header_buf.read_u8()?;
        header.vib_depth = header_buf.read_u8()?;
        header.vib_rate = header_buf.read_u8()?;

        header.fadeout = header_buf.read_u16::<LittleEndian>()?;

        // if !header_buf.get_ref().0.is_empty() {
        //     eprintln!("Some header buffer data wasn't read!")
        // }

        Ok((header, remainder))
    }

    pub fn name(&self) -> &BStr {
        BStr::new(&self.name)
    }
}

#[derive(Debug)]
pub struct Instrument {
    /// The instrument header.
    pub header: InstHeader,

    /// The samples used for this instrument.
    pub samples: Vec<Sample>,
}
impl Instrument {
    pub fn parse(mut buf: &[u8]) -> io::Result<(Self, &[u8])> {
        let header;
        (header, buf) = InstHeader::parse(buf)?;

        if header.n_samples == 0 {
            let inst = Self {
                header,
                samples: Vec::new(),
            };
            return Ok((inst, buf));
        }

        // let mut sample_buf = header_buf;

        // Sample processing

        let mut headers = Vec::with_capacity(header.n_samples.into());
        let mut samples = Vec::with_capacity(header.n_samples.into());

        // Reading in headers
        for _ in 0..headers.capacity() {
            let header;
            (header, buf) = SampleHeader::from_reader(buf)?;
            headers.push(header)
        }

        // Reading in raw data + paring with headers
        for header in headers {
            let data = if header.length == 0 {
                SampleData::default()
            } else {
                // Unwrap gets optimised out, we aren't targeting 16-bit systems
                let data;
                (data, buf) = SampleData::from_reader(buf, &header)?;
                data
            };
            samples.push(Sample { header, data });
        }

        let inst = Self { header, samples };
        Ok((inst, buf))
    }
}

#[derive(Debug, Default, Clone, Copy)]
// #[repr(C)]
pub struct EnvelopePoint {
    frame_number: u16,
    value: u16,
}

fn read_to_envelope<R: io::Read>(mut r: R, env: &mut [EnvelopePoint]) -> io::Result<()> {
    for point in env {
        point.frame_number = r.read_u16::<LittleEndian>()?;
        point.value = r.read_u16::<LittleEndian>()?;
    }
    Ok(())
}

pub fn read_instruments(mut r: &[u8], count: usize) -> io::Result<(Vec<Instrument>, &[u8])> {
    let mut insts = Vec::with_capacity(count);
    for _ in 0..count {
        let inst;
        (inst, r) = Instrument::parse(r)?;
        insts.push(inst);
    }
    Ok((insts, r))
}
