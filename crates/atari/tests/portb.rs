use atari::Atari130Xe;
use board::Bus;

fn atari() -> Atari130Xe {
    Atari130Xe::new(vec![0x05; 0x4000], vec![0xBA; 0x2000])
}

fn set_portb(bus: &mut Atari130Xe, value: u8) {
    bus.write(0xD303, 0x00); // reach the direction register
    bus.write(0xD301, 0xFF); // all outputs
    bus.write(0xD303, 0x04); // reach the port
    bus.write(0xD301, value);
}

#[test]
fn power_on_has_the_os_in_and_basic_out() {
    let mut bus = atari();

    assert_eq!(bus.read(0xC000), 0x05);
    assert_eq!(bus.read(0xA000), 0x00);
}

#[test]
fn clearing_bit_1_brings_in_basic() {
    let mut bus = atari();
    set_portb(&mut bus, 0xFD);

    assert_eq!(bus.read(0xA000), 0xBA);
}

#[test]
fn clearing_bit_0_swaps_the_os_for_ram() {
    let mut bus = atari();
    set_portb(&mut bus, 0xFE);
    bus.write(0xC000, 0x42);

    assert_eq!(bus.read(0xC000), 0x42);
}

#[test]
fn clearing_bit_7_maps_self_test_rom_at_5000() {
    let mut os = vec![0x05; 0x4000];
    os[0x1000] = 0x5E; // the part hidden under the I/O chips
    let mut bus = Atari130Xe::new(os, vec![0xBA; 0x2000]);

    set_portb(&mut bus, 0x7F);
    bus.write(0x5000, 0x42);
    assert_eq!(bus.read(0x5000), 0x5E);

    set_portb(&mut bus, 0xFF);
    assert_eq!(bus.read(0x5000), 0x00); // RAM again, untouched
}
