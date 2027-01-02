use atari::Atari130Xe;
use board::Bus;

fn atari() -> Atari130Xe {
    Atari130Xe::new(vec![0; 0x4000], vec![0; 0x2000])
}

fn run(bus: &mut Atari130Xe, cycles: u32) {
    for _ in 0..cycles {
        bus.tick();
    }
}

#[test]
fn power_on_has_no_pending_irqs_and_irq_line_is_low() {
    let mut bus = atari();

    assert_eq!(bus.read(0xD20E), 0xFF);
    assert!(!bus.lines().irq);
}

#[test]
fn writing_serout_asserts_output_data_needed_irq_when_enabled() {
    let mut bus = atari();
    bus.write(0xD20E, 0x10); // enable SEROUT (bit 4)
    bus.write(0xD20D, 0x31); // send drive 1 command byte

    run(&mut bus, 1000);

    assert_eq!(bus.read(0xD20E) & 0x10, 0);
    assert!(bus.lines().irq);
}

#[test]
fn clearing_an_irqen_bit_acknowledges_it_and_drops_the_irq_line() {
    let mut bus = atari();
    bus.write(0xD20E, 0x10);
    bus.write(0xD20D, 0x31);
    run(&mut bus, 1000);
    assert!(bus.lines().irq);

    bus.write(0xD20E, 0x00); // OS clears bit 4 to acknowledge

    assert_eq!(bus.read(0xD20E), 0xFF);
    assert!(!bus.lines().irq);
}

#[test]
fn finishing_transmission_asserts_xmtdon_irq_when_enabled() {
    let mut bus = atari();
    bus.write(0xD20E, 0x08); // enable XMTDON (bit 3)
    bus.write(0xD20D, 0x31);

    run(&mut bus, 2000);

    assert_eq!(bus.read(0xD20E) & 0x08, 0);
    assert!(bus.lines().irq);
}

#[test]
fn key_down_latches_kbcode_clears_skstat_bit_2_and_asserts_key_irq() {
    let mut bus = atari();
    bus.write(0xD20E, 0x40); // IRQEN: enable keyboard IRQ (bit 6)

    bus.key_down(0x3F); // Atari scan code for 'A'

    assert_eq!(bus.read(0xD209), 0x3F); // KBCODE
    assert_eq!(bus.read(0xD20F) & 0x04, 0); // SKSTAT bit 2 low while held
    assert_eq!(bus.read(0xD20E) & 0x40, 0); // IRQST bit 6 low (pending)
    assert!(bus.lines().irq);
}

#[test]
fn key_up_releases_skstat_bit_2() {
    let mut bus = atari();
    bus.key_down(0x3F);
    assert_eq!(bus.read(0xD20F) & 0x04, 0);

    bus.key_up();
    assert_ne!(bus.read(0xD20F) & 0x04, 0);
}
