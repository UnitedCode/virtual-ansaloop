//! Contact pulses and a model of the two panel input shift registers.
use std::collections::VecDeque;

#[derive(Default)]
pub(crate) struct Panel {
    contacts: [VecDeque<(u64, u64)>; 16],
    shift: u16,
    clock: bool,
}

impl Panel {
    pub fn press(&mut self, step: usize, now: u64) -> Result<(), String> {
        let queue = self
            .contacts
            .get_mut(step)
            .ok_or("unknown sequencer step")?;
        if queue.len() >= 16 {
            return Err("step button queue is full".into());
        }
        let start = queue
            .back()
            .map_or(now, |&(_, end)| now.max(end + 16_000_000));
        queue.push_back((start, start + 24_000_000));
        Ok(())
    }

    pub fn data_pin(&mut self, outputs: u16, now: u64) -> (u16, u16) {
        let clock = outputs & (1 << 3) != 0;
        if outputs & (1 << 2) == 0 {
            self.shift = u16::MAX;
            for (step, queue) in self.contacts.iter_mut().enumerate() {
                while queue.front().is_some_and(|&(_, end)| now >= end) {
                    queue.pop_front();
                }
                if queue.front().is_some_and(|&(start, _)| now >= start) {
                    self.shift &= !(1 << step);
                }
            }
        } else if clock && !self.clock {
            self.shift = (self.shift >> 1) | (1 << 15);
        }
        self.clock = clock;
        (1 << 4, (self.shift & 1) << 4)
    }
}
