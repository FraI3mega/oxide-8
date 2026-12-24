use crate::{display::Display, emulator::Emulator};

mod display;
mod emulator;
fn main() {
    println!("Hello, world!");
    let emulator = Emulator::new();
    let display = Display::new();
}
