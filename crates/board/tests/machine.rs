use board::{Bus, Machine, MemoryMap};
use mos6502::Op;

#[test]
fn counter_runs_from_rom() {
    let mut rom = [0; 0x4000];
    rom[..11].copy_from_slice(&[
        0xA9, 0x00, // $C000       LDA #$00
        0x8D, 0x00, 0x02, // $C002 loop: STA $0200
        0x18, //             CLC
        0x69, 0x01, //             ADC #$01
        0x4C, 0x02, 0xC0, //             JMP loop
    ]);
    rom[0x3FFC..0x3FFE].copy_from_slice(&[0x00, 0xC0]); // reset vector

    let mut machine = Machine::new(MemoryMap::new(rom));
    let mut written = Vec::new();

    while written.len() < 3 {
        if let Op::Write(value) = machine.tick().op {
            written.push(value);
        }
    }

    assert_eq!(written, [0, 1, 2]);
    assert_eq!(machine.bus_mut().read(0x0200), 2);
}
