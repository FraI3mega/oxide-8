use crate::emulator::Emulator;

mod display;
mod emulator;
fn main() {
    println!("Hello, world!");
    let emulator = Emulator::new();
}
