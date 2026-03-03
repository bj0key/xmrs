use std::io;

use byteorder::ReadBytesExt;

pub(crate) trait ReaderExt: ReadBytesExt {
    /// Read the inferred number of bytes into an array.
    fn read_to_array<const N: usize>(&mut self) -> io::Result<[u8; N]>;

    /// Read the given number of bytes into a `Vec`.
    fn read_to_vec(&mut self, count: usize) -> io::Result<Vec<u8>>;
}

impl<T: ReadBytesExt> ReaderExt for T {
    #[inline(always)]
    fn read_to_array<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let mut buf = [0u8; N];
        self.read_exact(&mut buf)?;
        Ok(buf)
    }

    #[inline(always)]
    fn read_to_vec(&mut self, count: usize) -> io::Result<Vec<u8>> {
        let mut buf = vec![0u8; count];
        self.read_exact(&mut buf)?;
        Ok(buf)
    }
}
