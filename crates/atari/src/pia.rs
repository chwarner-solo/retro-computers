#[derive(Default)]
pub(crate) struct Pia {
    output: u8,
    direction: u8,
    control: u8,
}

impl Pia {
    const DATA_SELECT: u8 = 0x04;

    pub(crate) fn port_b(&self) -> u8 {
        self.output | !self.direction
    }

    pub(crate) fn read(&self, addr: u16) -> u8 {
        match addr & 0x03 {
            1 if self.control & Self::DATA_SELECT != 0 => self.port_b(),
            1 => self.direction,
            3 => self.control,
            _ => 0xFF,
        }
    }

    pub(crate) fn write(&mut self, addr: u16, value: u8) {
        match addr & 0x03 {
            1 if self.control & Self::DATA_SELECT != 0 => self.output = value,
            1 => self.direction = value,
            3 => self.control = value,
            _ => {}
        }
    }
}
