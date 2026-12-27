use board::{Bus, MemoryMap};

fn map() -> MemoryMap {
    let mut rom = [0; 0x4000];
    rom[0] = 0x11;
    rom[0x3FFF] = 0x22;
    MemoryMap::new(rom)
}

#[test]
fn ram_read_back_what_was_written() {
    let mut bus = map();
    for addr in [0x0000, 0x7FFF] {
        bus.write(addr, 0x42);
        assert_eq!(bus.read(addr), 0x42, "{addr:#06x}");
    }
}

#[test]
fn rom_fills_the_top_16k() {
    let mut bus = map();
    assert_eq!(bus.read(0xC000), 0x11);
    assert_eq!(bus.read(0xFFFF), 0x22);
}

#[test]
fn rom_ignores_writes() {
    let mut bus = map();
    bus.write(0xC000, 0x99);
    assert_eq!(bus.read(0xC000), 0x11);
}

#[test]
fn unmapped_address_read_as_ff() {
    let mut bus = map();
    bus.write(0x8000, 0x42);
    assert_eq!(bus.read(0x8000), 0xFF);
}
