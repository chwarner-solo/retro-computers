mod command;

use std::io;

use atari::Atari130Xe;
use board::{Debugger, Event, Machine};
use command::Action;

fn main() -> io::Result<()> {
    let os = std::fs::read("roms/ATARIXL.ROM")?;
    let basic = std::fs::read("roms/ATARIBAS.ROM")?;

    let mut dbg = Debugger::new(Machine::new(Atari130Xe::new(os, basic)));

    println!("enter = step, r = run, b <hex> = break, q = quit");
    for line in io::stdin().lines() {
        match command::parse(&line?) {
            Some(Action::Send(cmd)) => match dbg.handle(cmd) {
                Event::Stopped(snap) => println!("{snap} {}", dbg.next_instruction()),
                Event::Running => println!("cycle budget spent"),
                Event::BreakSet(addr) => println!("breakpoint at {addr:04x}"),
            },
            Some(Action::Quit) => break,
            Some(Action::Steps(count)) => {
                for _ in 0..count {
                    let snap = dbg.step();
                    println!("{snap} {}", dbg.next_instruction());
                }
            }
            Some(Action::Dump(addr)) => {
                print!("{addr:04X}:");
                for offset in 0..16 {
                    print!(" {:02X}", dbg.peek(addr.wrapping_add(offset)));
                }
                println!();
            }
            None => println!("?"),
        }
    }
    Ok(())
}
