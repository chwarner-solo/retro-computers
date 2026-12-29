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
        AluOp::Adc => {
            let sum = add_binary(a, m, p.carry());
            let p = p.with_carry(sum.carry).with_overflow(sum.overflow);
            (sum.value, p.with_nz(sum.value))
        }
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
        AluOp::Sbc => evaluate(AluOp::Adc, a, !m, p),
    }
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
