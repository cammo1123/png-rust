use byteorder::{BigEndian, ByteOrder};
use std::mem::size_of;

pub fn read_num<T: ByteOrderNum>(buf: &[u8], offset: &mut usize) -> Option<T> {
    if *offset + size_of::<T>() > buf.len() {
        return None;
    }
    let val = T::read::<BigEndian>(&buf[*offset..*offset + size_of::<T>()]);
    *offset += size_of::<T>();
    Some(val)
}

pub trait ByteOrderNum: Sized {
    fn read<B: ByteOrder>(bytes: &[u8]) -> Self;
}

impl ByteOrderNum for u8 {
    fn read<B: ByteOrder>(bytes: &[u8]) -> Self {
        bytes[0]
    }
}

impl ByteOrderNum for u16 {
    fn read<B: ByteOrder>(bytes: &[u8]) -> Self {
        B::read_u16(bytes)
    }
}

impl ByteOrderNum for u32 {
    fn read<B: ByteOrder>(bytes: &[u8]) -> Self {
        B::read_u32(bytes)
    }
}

impl ByteOrderNum for u64 {
    fn read<B: ByteOrder>(bytes: &[u8]) -> Self {
        B::read_u64(bytes)
    }
}