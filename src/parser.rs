use crate::{chunk::Chunk, stream_ops::read_num};

pub struct Parser {
	cursor: usize,

	data: Vec<u8>,
	pub chunks: Vec<Chunk>,
}

impl Parser {
	pub fn new(data: Vec<u8>) -> Self {
		Self {
			cursor: 0,
			
			data,
			chunks: Vec::new(),
		}
	}

	fn get(&self, index: usize) -> u8 {
		self.data[index]
	}

	fn match_bytes<const LEN: usize>(&self, to_match: [u8; LEN]) -> bool {
		for i in self.cursor..(self.cursor + LEN) {
			if self.get(i) != to_match[i - self.cursor] {
				return false;
			}
		}

		true
	}

	fn consume_bytes<const LEN: usize>(&mut self, to_consume: [u8; LEN], error_message: &str) {
		if self.match_bytes(to_consume) {
			self.cursor += LEN;
			return;
		}

		panic!("{}", error_message)
	}

	fn read_bytes(&mut self, len: usize) -> Vec<u8> {
		let mut ret = Vec::new();
		
		for i in self.cursor..(self.cursor + len) {
			ret.push(self.get(i));
		}

		self.cursor += len;
		ret
	}

	fn read_array<const N: usize>(&mut self) -> Option<[u8; N]> {
		if self.cursor + N > self.data.len() {
			return None;
		}

		let mut arr = [0u8; N];
		arr.copy_from_slice(&self.data[self.cursor..self.cursor + N]);
		self.cursor += N;
		Some(arr)
	}

	fn verify_signature(&mut self) {
		self.consume_bytes([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A], "Failed to verify signature");
	}

	pub fn scan(&mut self) {
		self.cursor = 0;
		self.verify_signature();

		while self.cursor < self.data.len() {
			let size: u32 = read_num(&self.data, &mut self.cursor)
				.expect("failed to read chunk size");

			let chunk_type = self.read_array::<4>().expect("Failed to read chunk type");
			let chunk_data = if size > 0 { Some(self.read_bytes(size as usize)) } else { None };
			let crc = self.read_array::<4>().expect("Failed to read crc");
			let chunk = Chunk::new(size, chunk_type, chunk_data, crc);

			self.chunks.push(chunk);
		}
	}
}