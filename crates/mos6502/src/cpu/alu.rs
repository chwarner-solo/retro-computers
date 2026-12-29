use crate::{
    cpu::Status,
    decode::{AluOp, Flag},
};

pub(super) struct Sum {
    pub value: u8,
    pub carry: bool,
    pub overflow: bool,
}

pub(super) fn evaluate(op: AluOp, a: u8, m: u8, p: Status) -> (u8, Status) {
    match op {
        AluOp::Adc if p.decimal() => adc_decimal(a, m, p),
        AluOp::Adc => adc_binary(a, m, p),
        AluOp::And => (a & m, p.with_nz(a & m)),
        AluOp::Ora => (a | m, p.with_nz(a | m)),
        AluOp::Eor => (a ^ m, p.with_nz(a ^ m)),
        AluOp::Bit => {
            let p = p
                .with(Flag::Zero, a & m == 0)
                .with(Flag::Negative, m & 0x80 != 0)
                .with(Flag::Overflow, m & 0x40 != 0);
            (a, p)
        }
        AluOp::Asl => shifted(m << 1, m & 0x80 != 0, p),
        AluOp::Rol => shifted(m << 1 | u8::from(p.carry()), m & 0x80 != 0, p),
        AluOp::Lsr => shifted(m >> 1, m & 0x01 != 0, p),
        AluOp::Ror => shifted(m >> 1 | u8::from(p.carry()) << 7, m & 0x01 != 0, p),
        AluOp::Inc => (m.wrapping_add(1), p.with_nz(m.wrapping_add(1))),
        AluOp::Dec => (m.wrapping_sub(1), p.with_nz(m.wrapping_sub(1))),
        AluOp::Sbc => {
            let (binary, flags) = adc_binary(a, !m, p);
            let result = if p.decimal() {
                sbc_decimal(a, m, p.carry())
            } else {
                binary
            };
            (result, flags)
        }
    }
}

fn adc_binary(a: u8, m: u8, p: Status) -> (u8, Status) {
    let sum = add_binary(a, m, p.carry());
    let p = p.with_carry(sum.carry).with_overflow(sum.overflow);
    (sum.value, p.with_nz(sum.value))
}

fn adc_decimal(a: u8, m: u8, p: Status) -> (u8, Status) {
    let binary = add_binary(a, m, p.carry()).value;

    let mut low = u16::from(a & 0x0F) + u16::from(m & 0x0F) + u16::from(p.carry());
    if low >= 0x0A {
        low = ((low + 0x06) & 0x0F) + 0x10;
    }
    let mut sum = u16::from(a & 0xF0) + u16::from(m & 0xF0) + low;

    let half = sum as u8;
    let p = p
        .with(Flag::Zero, binary == 0)
        .with(Flag::Negative, half & 0x80 != 0)
        .with(Flag::Overflow, (a ^ half) & (m ^ half) & 0x80 != 0);

    if sum >= 0xA0 {
        sum += 0x60;
    }
    (sum as u8, p.with_carry(sum > 0xFF))
}

fn sbc_decimal(a: u8, m: u8, carry: bool) -> u8 {
    let mut low = i16::from(a & 0x0F) - i16::from(m & 0x0F) - i16::from(!carry);
    if low < 0 {
        low = ((low - 0x06) & 0x0F) - 0x10;
    }
    let mut result = i16::from(a & 0xF0) - i16::from(m & 0xF0) + low;
    if result < 0 {
        result -= 0x60;
    }
    result as u8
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

fn shifted(result: u8, carry: bool, p: Status) -> (u8, Status) {
    (result, p.with_carry(carry).with_nz(result))
}
