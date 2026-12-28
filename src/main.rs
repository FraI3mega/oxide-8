#![feature(file_buffered)]
use std::{array, fs::File, io::Read, thread, time::Duration};

use crate::{display::Display, emulator::Emulator};

mod display;
mod emulator;
fn main() {
    let mut emulator = Emulator::new();
    let mut display = Display::new();

    let file = File::open_buffered("program.ch8").unwrap();
    let mut program: Vec<u8> = file.bytes().map(|x| x.unwrap()).collect();

    emulator.load_into_memory(0x200, &program).unwrap();

    display.print_display();
    loop {
        emulator.step(&mut display).unwrap();
        display.print_in_place();
        thread::sleep(Duration::from_millis(1));
    }
}
