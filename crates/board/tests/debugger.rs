use board::{Debugger, FlatRam, Machine};

fn debugger(program: &[u8]) -> Debugger<Machine<FlatRam>> {
    let mut image = vec![0; 0x1_0000];
    image[0x8000..0x8000 + program.len()].copy_from_slice(program);
    image[0xFFFC..0xFFFE].copy_from_slice(&[0x00, 0x80]);
    Debugger::new(Machine::new(FlatRam::new(image)))
}

#[test]
fn step_runs_one_instruction_at_a_time() {
    let mut dbg = debugger(&[0xEA, 0xA9, 0x42]);

    assert_eq!(dbg.step().pc, 0x8000); // out of reset
    assert_eq!(dbg.step().pc, 0x8001);

    let snap = dbg.step();
    assert_eq!((snap.pc, snap.a), (0x8003, 0x42));
}

#[test]
fn step_returns_when_the_cpu_jams() {
    let mut dbg = debugger(&[0x02]);
    dbg.step();

    assert!(dbg.step().jammed);
}
