use std::time::{Duration, Instant};

use thiserror::Error;

use crate::display::Display;

#[derive(Error, Debug)]
pub enum EmulatorError {
    #[error("Return address stack exceeded 16 items")]
    StackLenExceeded,
    #[error("Attempted to return from subroutine with an empty return address stack")]
    RetOnEmptyStack,
    #[error("Attempted to use out of bounds memory")]
    MemoryAddressOutOfBounds,
}

#[derive(Debug)]
pub struct EmulatorConfig {
    /// If true writes the Vy register into Vx on shift operation
    shift_write_vy_into_vx: bool,
    /// If true jump to nnn + V0, else jump to Vx + nn
    offset_jump_v0: bool,
}

impl Default for EmulatorConfig {
    fn default() -> Self {
        Self {
            shift_write_vy_into_vx: true,
            offset_jump_v0: true,
        }
    }
}

#[derive(Debug)]
pub struct Emulator {
    ram: [u8; 4096],
    program_counter: usize,
    index: usize,
    /// stores return adresses when jumping
    address_stack: [usize; 16],
    address_stack_ptr: usize,
    delay_timer: u8,
    sound_timer: u8,
    last_tick: Instant,
    since_last_timer_decrement: Duration,
    register: [u8; 16],
    config: EmulatorConfig,
}

impl Emulator {
    pub fn new() -> Self {
        let mut emulator = Self {
            ram: [0; 4096],
            program_counter: 0x200,
            index: 0x0,
            address_stack: [0; 16],
            address_stack_ptr: 0,
            delay_timer: 0x0,
            sound_timer: 0x0,
            last_tick: Instant::now(),
            since_last_timer_decrement: Duration::from_secs(0),
            register: [0; 16],
            config: EmulatorConfig::default(),
        };
        emulator.insert_font();
        emulator
    }

    pub fn load_into_memory(
        &mut self,
        start_address: usize,
        data: &[u8],
    ) -> Result<(), EmulatorError> {
        for (cur_address, byte) in (start_address..).zip(data.iter()) {
            if let Some(cell) = self.ram.get_mut(cur_address) {
                *cell = *byte;
            } else {
                return Err(EmulatorError::MemoryAddressOutOfBounds);
            }
        }
        Ok(())
    }

    fn insert_font(&mut self) {
        const FONT: [u8; 80] = [
            0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
            0x20, 0x60, 0x20, 0x20, 0x70, // 1
            0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
            0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
            0x90, 0x90, 0xF0, 0x10, 0x10, // 4
            0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
            0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
            0xF0, 0x10, 0x20, 0x40, 0x40, // 7
            0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
            0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
            0xF0, 0x90, 0xF0, 0x90, 0x90, // A
            0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
            0xF0, 0x80, 0x80, 0x80, 0xF0, // C
            0xE0, 0x90, 0x90, 0x90, 0xE0, // D
            0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
            0xF0, 0x80, 0xF0, 0x80, 0x80, // F
        ];
        let mut font_iter = FONT.into_iter();
        for byte in &mut self.ram[0x50..] {
            match font_iter.next() {
                Some(sprite_byte) => *byte = sprite_byte,
                None => break,
            }
        }
    }

    pub fn step(&mut self, display: &mut Display) -> Result<(), EmulatorError> {
        let pc = self.program_counter;
        let instruction = u16::from_be_bytes([self.ram[pc], self.ram[pc + 1]]);
        self.program_counter += 2;

        //Decode

        // 0x#000
        let op_code = (instruction & 0xF000) >> 12;
        // 0x0X00
        let x = ((instruction & 0x0F00) >> 8) as usize;
        // 0x00Y0
        let y = ((instruction & 0x00F0) >> 4) as usize;
        // 0x000N
        let n = (instruction & 0x000F) as u8;
        // 0x00NN
        let nn = (instruction & 0x00FF) as u8;
        // 0x0NNN
        let nnn = instruction & 0x0FFF;

        match op_code {
            // Jumps and subroutines
            0x0 => {
                if nnn == 0x0E0 {
                    display.clear(); // clear dislay
                } else if nnn == 0x0EE {
                    // return from subroutine
                    if let Some(decremented) = self.address_stack_ptr.checked_sub(1) {
                        self.address_stack_ptr = decremented;
                    } else {
                        return Err(EmulatorError::RetOnEmptyStack);
                    }
                    self.program_counter = self.address_stack[self.address_stack_ptr];
                }
            }
            0x1 => self.program_counter = nnn as usize,

            0x2 => {
                //store current address in stack, and jump to given
                self.address_stack[self.address_stack_ptr] = self.program_counter;
                if self.address_stack_ptr == 16 {
                    return Err(EmulatorError::StackLenExceeded);
                }
                self.address_stack_ptr += 1;
                self.program_counter = nnn as usize;
            }

            0xB => {
                if self.config.offset_jump_v0 {
                    self.program_counter = (nnn + u16::from(self.register[0])) as usize;
                } else {
                    self.program_counter = (nn + self.register[x]) as usize;
                }
            }

            // conditional skip
            0x3 => {
                if self.register[x] == nn {
                    self.program_counter += 2;
                }
            }
            0x4 => {
                if self.register[x] != nn {
                    self.program_counter += 2;
                }
            }
            0x5 => {
                if self.register[x] == self.register[y] {
                    self.program_counter += 2;
                }
            }
            0x9 => {
                if self.register[x] != self.register[y] {
                    self.program_counter += 2;
                }
            }

            /// arithemtic and load
            0x6 => self.register[x] = nn,
            0x7 => self.register[x] = self.register[x].overflowing_add(nn).0,
            0x8 => self.ali(x, y, n),
            0xA => self.index = nnn as usize,
            0xC => self.register[x] = nn & rand::random::<u8>(),

            0xD => self.draw(display, x, y, n),

            0xF => self.fx(x, nn),
            _ => panic!("Undefined instruction"),
        }
        self.advance_timer();
        Ok(())
    }
    fn draw(&mut self, display: &mut Display, x: usize, y: usize, n: u8) {
        let cord_x = self.register[x];
        let cord_y = self.register[y];
        let sprite_data = &self.ram[self.index..self.index + n as usize];
        let did_overlap = display.draw_sprite(sprite_data, cord_x, cord_y);
        self.register[0xFusize] = u8::from(did_overlap);
    }
    fn ali(&mut self, x: usize, y: usize, n: u8) {
        let overwrite_vx = self.config.shift_write_vy_into_vx;
        let mut vx = self.register[x];
        let vy = self.register[y];
        let mut carry = false;
        match n {
            0x0 => {
                vx = vy; // ld Vx Vy
                carry = self.register[0xF] == 1;
            }
            0x1 => vx |= vy,
            0x2 => vx &= vy,
            0x3 => vx ^= vy,
            0x4 => (vx, carry) = vx.overflowing_add(vy),
            0x5 => {
                let (diff, borrow) = vx.overflowing_sub(vy);
                vx = diff;
                carry = !borrow;
            }
            0x7 => {
                let (diff, borrow) = vy.overflowing_sub(vx);
                vx = diff;
                carry = !borrow;
            }

            0x6 => {
                if overwrite_vx {
                    vx = vy;
                }
                carry = (vx & 0b1) != 0;
                vx >>= 1;
            }
            0xE => {
                if overwrite_vx {
                    vx = vy;
                }
                carry = (vx & 0b1000_0000) != 0;
                vx <<= 1;
            }

            _ => panic!("Invalid n in 8XYn instruction"),
        }
        self.register[x] = vx;
        self.register[0xF] = u8::from(carry);
    }
    fn advance_timer(&mut self) {
        let period = Duration::from_secs_f64(1.0 / 60.0);
        let current_time = Instant::now();
        self.since_last_timer_decrement += current_time.duration_since(self.last_tick);
        self.last_tick = current_time;

        while self.since_last_timer_decrement >= period {
            self.since_last_timer_decrement -= period;
            self.delay_timer = self.delay_timer.saturating_sub(1);
            self.sound_timer = self.sound_timer.saturating_sub(1);
        }
    }
    const fn fx(&mut self, x: usize, nn: u8) {
        let vx = self.register[x];
        match nn {
            // Timer instructions
            0x07 => self.register[x] = self.delay_timer,
            0x15 => self.delay_timer = vx,
            0x18 => self.sound_timer = vx,

            0x1E => {
                self.index += vx as usize;
                if self.index > 0x0FFF {
                    self.register[0xF] = 1;
                }
            }
            _ => panic!("Invalid nn in Fxnn instruction"),
        }
    }
}
