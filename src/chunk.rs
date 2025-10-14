use crc::{Crc, CRC_32_ISO_HDLC};

const CRC_ENGINE: Crc<u32> = Crc::<u32>::new(&CRC_32_ISO_HDLC);

pub struct Chunk {
	pub size: u32,
	pub chunk_type: [u8; 4],
	pub chunk_type_str: String,
	pub chunk_data: Option<Vec<u8>>,
	pub crc: [u8; 4],
}

impl Chunk {
	pub fn new(size: u32, chunk_type: [u8; 4], chunk_data: Option<Vec<u8>>, crc: [u8; 4]) -> Self {
		let chunk = Self {
			size,
			chunk_type,
			chunk_type_str: String::from_utf8_lossy(&chunk_type).to_string(),
			chunk_data,
			crc
		};

		if !chunk.verify() {
			panic!("Failed to verify chunks");
		}

		chunk
	}

	pub fn print(&self) {
		println!("=== CHUNK ===");
		println!("size: {:?}", self.size);
		println!("type: {}", &self.chunk_type_str);
		println!("data: {:?}", self.chunk_data);
		println!("crc : {:?}", self.crc);
		println!();
	}

	pub fn verify(&self) -> bool {
        let mut crc_input = Vec::new();
        crc_input.extend_from_slice(&self.chunk_type);
        if let Some(ref data) = self.chunk_data {
            crc_input.extend_from_slice(data);
        }
        let calculated_crc = CRC_ENGINE.checksum(&crc_input);
        let stored_crc = u32::from_be_bytes(self.crc);
        calculated_crc == stored_crc
    }
}