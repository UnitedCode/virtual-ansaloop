use super::RATE;

#[derive(Default)]
struct Voice {
    channel: u8,
    note: u8,
    held: bool,
    phase: f32,
    increment: f32,
    level: f32,
    velocity: f32,
}

#[derive(Default)]
pub(crate) struct Keyboard {
    voices: [Voice; 16],
    sustain: [bool; 16],
    sounding: bool,
    pub input: bool,
}

impl Keyboard {
    pub fn release(&mut self) {
        self.sustain.fill(false);
        for voice in &mut self.voices {
            voice.held = false;
        }
    }

    pub fn message(&mut self, bytes: &[u8]) {
        let [status, note, velocity] = *bytes else {
            return;
        };
        if note > 127 || velocity > 127 {
            return;
        }
        let channel = status & 15;
        match status & 0xf0 {
            0x90 if velocity != 0 => {
                self.sounding = true;
                let index = self
                    .voices
                    .iter()
                    .position(|voice| {
                        voice.channel == channel
                            && voice.note == note
                            && (voice.held || voice.level > 0.)
                    })
                    .or_else(|| {
                        self.voices
                            .iter()
                            .position(|voice| !voice.held && voice.level == 0.)
                    })
                    .unwrap_or_else(|| {
                        self.voices
                            .iter()
                            .enumerate()
                            .min_by(|(_, a), (_, b)| a.level.total_cmp(&b.level))
                            .map_or(0, |(index, _)| index)
                    });
                self.voices[index] = Voice {
                    channel,
                    note,
                    held: true,
                    increment: 440. * 2f32.powf((f32::from(note) - 69.) / 12.) / RATE as f32,
                    velocity: f32::from(velocity) / 127.,
                    ..Voice::default()
                };
            }
            0x80 | 0x90 => {
                for voice in &mut self.voices {
                    if voice.channel == channel && voice.note == note {
                        voice.held = false;
                    }
                }
            }
            0xb0 if note == 64 => self.sustain[usize::from(channel)] = velocity >= 64,
            0xb0 if matches!(note, 120 | 123) => {
                self.sustain[usize::from(channel)] = false;
                for voice in &mut self.voices {
                    if voice.channel == channel {
                        voice.held = false;
                        if note == 120 {
                            voice.level = 0.;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub fn sample(&mut self) -> f32 {
        if !self.sounding {
            return 0.;
        }
        self.sounding = false;
        let mut output = 0.;
        for voice in &mut self.voices {
            if !voice.held && voice.level == 0. {
                continue;
            }
            if voice.held || self.sustain[usize::from(voice.channel)] {
                voice.level += (voice.velocity - voice.level) * 0.009;
            } else {
                voice.level *= 0.996;
                if voice.level < 0.00005 {
                    voice.level = 0.;
                }
            }
            self.sounding |= voice.held || voice.level > 0.;
            voice.phase = (voice.phase + voice.increment).fract();
            output += (4. * (voice.phase - 0.5).abs() - 1.) * voice.level * 0.105;
        }
        output.clamp(-0.65, 0.65)
    }
}
