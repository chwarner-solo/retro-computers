pub(super) struct Sum {
    pub value: u8,
    pub carry: bool,
    pub overflow: bool,
}

pub(super) const fn add_binary(a: u8, m: u8, carry_in: bool) -> Sum {
    let wide = a as u16 + m as u16 + carry_in as u16;
    let value = wide as u8;

    Sum {
        value,
        carry: wide > 0xFF,
        overflow: (a ^ value) & (m ^ value) & 0x80 != 0,
    }
}
