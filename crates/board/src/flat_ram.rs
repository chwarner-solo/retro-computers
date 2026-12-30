use crate::Bus;

pub struct FlatRam(Vec<u8>);

impl FlatRam {
    pub fn new(image: Vec<u8>) -> Self {
        assert_eq!(image.len(), 0x1_0000, "image must be 64K");
        Self(image)
    }
}

impl Bus for FlatRam {
    fn read(&mut self, addr: u16) -> u8 {
        self.0[usize::from(addr)]
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.0[usize::from(addr)] = value;
    }

    fn peek(&self, addr: u16) -> u8 {
        self.0[usize::from(addr)]
    }
}
