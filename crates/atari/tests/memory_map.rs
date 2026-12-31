use atari::Atari130Xe;
use board::Bus;

fn atari() -> Atari130Xe {
    let mut os = vec![0; 0x4000];
    os[0x0000] = 0xC0; // appears at $C000
    os[0x3FFC] = 0x34; // appears at $FFFC
    Atari130Xe::new(os, vec![0; 0x2000])
}

#[test]
fn os_rom_fills_its_two_regions_and_ignores_writes() {
    let mut bus = atari();
    bus.write(0xC000, 0x11);

    assert_eq!(bus.read(0xC000), 0xC0);
    assert_eq!(bus.read(0xFFFC), 0x34);
}

#[test]
fn low_memory_is_ram_and_io_is_not() {
    let mut bus = atari();
    bus.write(0x0600, 0x42);
    bus.write(0xD40A, 0x42);

    assert_eq!(bus.read(0x0600), 0x42);
    assert_eq!(bus.read(0xD40A), 0xFF); // no chip there yet
}
