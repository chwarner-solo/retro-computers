use chip::Processor;
use mos6502::{Cpu, Input, Op};

#[test]
fn counter_writes_successive_values() {
    let mut ram = vec![0u8; 0x1_0000];
    ram[0x8000..0x800B].copy_from_slice(&[
        0xA9, 0x00, //       LDA #$00
        0x8D, 0x00, 0x02, // loop: STA $0200
        0x18, //       CLC
        0x69, 0x01, //       ADC #$01
        0x4C, 0x02, 0x80, //       JMP loop
    ]);
    ram[0xFFFC..0xFFFE].copy_from_slice(&[0x00, 0x80]); // reset vector

    let mut cpu = Cpu::reset();
    let mut data = 0;
    let mut written = Vec::new();

    for _ in 0..4_000 {
        let (next, cycle) = cpu.tick(Input::data(data));
        cpu = next;
        let addr = usize::from(cycle.addr);
        match cycle.op {
            Op::Read => data = ram[addr],
            Op::Write(value) => {
                ram[addr] = value;
                written.push((cycle.addr, value));
            }
        }
    }

    let expected: Vec<(u16, u8)> = (0..=255).cycle().take(300).map(|v| (0x0200, v)).collect();
    assert_eq!(&written[..300], &expected[..]);
}
