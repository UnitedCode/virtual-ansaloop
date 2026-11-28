//! Two cascaded 74HC165s read active-low contacts, step 1 first.
pub struct Panel {
    previous: u16,
    older: u16,
    stable: u16,
}

impl Panel {
    pub const fn new() -> Self {
        Self {
            previous: 0,
            older: 0,
            stable: 0,
        }
    }

    pub unsafe fn pressed(&mut self) -> u16 {
        const PORT: u32 = 0x58020c00;
        const LOAD: u32 = 1 << 2;
        const CLOCK: u32 = 1 << 3;
        const DATA: u32 = 1 << 4;
        super::write(PORT + 0x18, LOAD << 16);
        super::write(PORT + 0x18, LOAD);
        let mut contacts = 0u16;
        for step in 0..16 {
            if super::read(PORT + 0x10) & DATA == 0 {
                contacts |= 1 << step;
            }
            super::write(PORT + 0x18, CLOCK);
            super::write(PORT + 0x18, CLOCK << 16);
        }
        // Commit each bit independently after three matching scans.
        let held = contacts & self.previous & self.older;
        let released = !(contacts | self.previous | self.older);
        let pressed = held & !self.stable;
        self.stable = (self.stable | held) & !released;
        self.older = self.previous;
        self.previous = contacts;
        pressed
    }
}
