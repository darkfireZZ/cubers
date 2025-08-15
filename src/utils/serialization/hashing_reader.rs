use {
    blake3::{Hash, Hasher},
    std::{
        cmp,
        io::{self, Read},
    },
};

const BUFFER_SIZE: usize = 16384;

/// A buffered reader wrapper that computes a hash of all bytes read.
///
/// [`HashingReader`] wraps any type implementing [`Read`], buffering input to reduce the number of
/// underlying read calls while simultaneously updating an internal hasher with all bytes read.
///
/// This allows to transparently read from a source and later obtain the hash of all consumed data,
/// without needing to perform hashing separately.
///
/// This implementation is **heavily inspired by the standard library's**
/// [`BufReader`](io::BufReader) design, adapting its buffering strategy for use with a streaming
/// hasher.
#[derive(Clone, Debug)]
pub struct HashingReader<R> {
    buffer: [u8; BUFFER_SIZE],
    pos: usize,
    filled: usize,
    inner: R,
    hasher: Hasher,
}

impl<R: Read> HashingReader<R> {
    /// Create a new [`HashingReader`].
    pub fn new(reader: R) -> Self {
        Self {
            buffer: [0; BUFFER_SIZE],
            pos: 0,
            filled: 0,
            inner: reader,
            hasher: Hasher::new(),
        }
    }

    /// Return the hash of the input.
    pub fn finalize(&self) -> Hash {
        self.hasher.finalize()
    }
}

impl<R: Read> Read for HashingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        // If we don't have any buffered data and we're doing a massive read
        // (larger than our internal buffer), bypass our internal buffer
        // entirely.
        if (self.pos == self.filled) && (buf.len() >= BUFFER_SIZE) {
            self.pos = 0;
            self.filled = 0;
            let count = self.inner.read(buf)?;
            self.hasher.update(&buf[0..count]);
            Ok(count)
        } else {
            if self.pos == self.filled {
                self.pos = 0;
                match self.inner.read(&mut self.buffer) {
                    Ok(count) => {
                        self.hasher.update(&self.buffer[0..count]);
                        self.filled = count;
                    }
                    Err(err) => {
                        self.filled = 0;
                        return Err(err);
                    }
                }
            }
            let count = cmp::min(self.filled - self.pos, buf.len());
            buf[0..count].copy_from_slice(&self.buffer[self.pos..self.pos + count]);
            self.pos += count;
            Ok(count)
        }
    }
}
