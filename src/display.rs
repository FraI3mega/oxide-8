pub struct Display {
    /// 64 pixels per row
    rows: [u64; 32],
}
impl Display {
    pub const fn new() -> Self {
        Self { rows: [0; 32] }
    }
    pub const fn toggle_pixel(&mut self, x: u16, y: u16) {
        self.rows[y as usize] = self.rows[y as usize] ^ (1 << (64 - x));
    }
    pub const fn clear(&mut self) {
        self.rows = [0u64; 32];
    }
}
