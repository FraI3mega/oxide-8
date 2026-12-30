use std::io::{self, Write};

pub struct Display {
    /// 64 pixels per row
    rows: [u64; 32],
}
impl Display {
    pub const fn new() -> Self {
        Self { rows: [0; 32] }
    }
    // return true if pixel was previoulsy on
    const fn toggle_pixel(&mut self, x: u8, y: u8) -> bool {
        let prev_state = self.rows[y as usize] & (1 << (63 - x)) != 0;
        self.rows[y as usize] = self.rows[y as usize] ^ (1 << (63 - x));
        prev_state
    }
    pub const fn clear(&mut self) {
        self.rows = [0u64; 32];
    }
    pub fn print_display(&self) {
        for row in self.rows {
            // dbg!(format_args!("{row:064b}"));

            for i in (0..64).rev() {
                if row & (1 << i) != 0 {
                    print!("#");
                } else {
                    print!(".");
                }
            }
            println!();
        }
    }
    pub fn print_in_place(&self) {
        print!("\x1b[?2026h\x1b[32A");

        for row in self.rows {
            let mut stdout = io::stdout();
            // dbg!(format_args!("{row:064b}"));
            print!("\r\x1b[K");

            for i in (0..64).rev() {
                if row & (1 << i) != 0 {
                    print!("█");
                } else {
                    print!(" ");
                }
            }
            println!();
            print!("\x1b[?2026l");
            stdout.flush().unwrap();
        }
    }
    /// Returns true on switching existing pixels
    pub fn draw_sprite(&mut self, sprite_data: &[u8], start_x: u8, start_y: u8) -> bool {
        let mut collided_with_pixel = false;
        let x = start_x % 64;
        for (y, row) in (start_y % 32..).zip(sprite_data.iter()) {
            if y >= 32 {
                break;
            }
            for indx in (0..8).rev() {
                let dx = 7 - indx;
                if row & 1 << indx != 0 && x + dx < 64 {
                    let did_overlap = self.toggle_pixel(x + dx, y);
                    if did_overlap {
                        collided_with_pixel = true;
                    }
                }
            }
        }
        collided_with_pixel
    }
}

#[test]
fn test_display_create() {
    let display = Display::new();
    assert_eq!(display.rows, [0u64; 32]);
}
