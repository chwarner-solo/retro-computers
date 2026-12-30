mod command;

use std::io;

use board::{Debugger, Event, FlatRam, Machine};
use command::Action;

fn main() -> io::Result<()> {
    let mut image = vec![0; 0x1_0000];
    image[0x8000..0x8004].copy_from_slice(&[0xE8, 0x4C, 0x00, 0x80]); // INX; JMP $8000
    image[0xFFFC..0xFFFE].copy_from_slice(&[0x00, 0x80]);

    let mut dbg = Debugger::new(Machine::new(FlatRam::new(image)));

    println!("enter = step, r = run, b <hex> = break, q = quit");
    for line in io::stdin().lines() {
        match command::parse(&line?) {
            Some(Action::Send(cmd)) => match dbg.handle(cmd) {
                Event::Stopped(snap) => println!("{snap} {}", dbg.next_instruction()),
                Event::Running => println!("cycle budget spent"),
                Event::BreakSet(addr) => println!("breakpoint at {addr:04x}"),
            },
            Some(Action::Quit) => break,
            None => println!("?"),
        }
    }
    Ok(())
}
