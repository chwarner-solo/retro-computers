use std::collections::VecDeque;

use board::{Bus, FlatRam, Machine};

struct History(VecDeque<(u16, u8)>);

impl Drop for History {
    fn drop(&mut self) {
        if std::thread::panicking() {
            for (addr, opcode) in &self.0 {
                eprintln!("{addr:04x}: {opcode:02x}");
            }
        }
    }
}

#[test]
#[ignore = "run on demand until the instruction set is complete"]
fn klause_6502_functional_test() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/6502_functional_test.bin"
    );
    let mut image = std::fs::read(path).expect("test image");
    image[0xFFFC..0xFFFE].copy_from_slice(&[00, 0x04]); // start at $0400

    let mut machine = Machine::new(FlatRam::new(image));
    let mut last_fetch = None;

    let mut history = History(VecDeque::new());

    let trap = loop {
        let cycle = machine.tick();
        if cycle.sync {
            if history.0.len() == 16 {
                history.0.pop_front();
            }
            history
                .0
                .push_back((cycle.addr, machine.bus_mut().read(cycle.addr)));

            // The same opcode fetched twice running means "jump to self".
            if last_fetch == Some(cycle.addr) {
                break cycle.addr;
            }
            last_fetch = Some(cycle.addr);
        }
    };

    let case = machine.bus_mut().read(0x0200);
    assert_eq!(
        trap, 0x3469,
        "trapped at {trap:#06x} in test case {case:#04x}"
    );
}
