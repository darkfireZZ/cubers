use std::io::{self, Read, Write};

mod hashing_reader;
pub use hashing_reader::HashingReader;

pub(crate) trait Serializable<const N: usize>: Copy {
    fn serialize(self) -> [u8; N];
    fn deserialize(bytes: [u8; N]) -> Self;
}

macro_rules! impl_serializable_int {
    ( $int:ty ) => {
        impl Serializable<{ (<$int>::BITS / 8) as usize }> for $int {
            fn serialize(self) -> [u8; (<$int>::BITS / 8) as usize] {
                self.to_le_bytes()
            }

            fn deserialize(bytes: [u8; (<$int>::BITS / 8) as usize]) -> Self {
                <$int>::from_le_bytes(bytes)
            }
        }
    };
}

impl_serializable_int!(u8);
impl_serializable_int!(u16);
impl_serializable_int!(u32);
impl_serializable_int!(u64);
impl_serializable_int!(u128);

pub(crate) fn deserialize_table<const N: usize, T: Serializable<N>, R: Read>(
    len: usize,
    reader: &mut R,
) -> io::Result<Vec<T>> {
    let mut bytes = [0; N];
    let mut buffer = Vec::with_capacity(len);
    for _ in 0..len {
        reader.read_exact(&mut bytes)?;
        buffer.push(T::deserialize(bytes));
    }
    Ok(buffer)
}

pub(crate) fn serialize_table<const N: usize, T: Serializable<N>, W: Write>(
    table: &[T],
    writer: &mut W,
) -> io::Result<()> {
    for elem in table {
        writer.write_all(&elem.serialize())?;
    }
    Ok(())
}
