use crate::mmio_map;
use crate::specs::POLYPHONIC_VOICES;
use n6800_arch::mmio::WriteOnly;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note {
    pub freq_hz: u16,
    pub duration_ms: u16,
    pub volume: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceChannel {
    pub active: bool,
    pub freq_hz: u16,
    pub remaining_ms: u16,
    pub volume: u8,
}

impl VoiceChannel {
    pub const fn empty() -> Self {
        Self {
            active: false,
            freq_hz: 0,
            remaining_ms: 0,
            volume: 0,
        }
    }
}

/// 4-voice polyphonic + monophonic synthesizer, loudspeaker, and vibration driver.
pub struct PolyphonicSynth {
    pub channels: [VoiceChannel; POLYPHONIC_VOICES],
    pub loudspeaker_on: bool,
    pub vibration_on: bool,
    pub master_volume: u8,
    base_addr: usize,
    ctrl_reg: WriteOnly<u32>,
}

impl PolyphonicSynth {
    pub const fn new() -> Self {
        Self {
            channels: [VoiceChannel::empty(); POLYPHONIC_VOICES],
            loudspeaker_on: true,
            vibration_on: false,
            master_volume: 6,
            base_addr: mmio_map::AUDIO_BASE,
            ctrl_reg: WriteOnly::new(mmio_map::AUDIO_BASE + 0x20),
        }
    }

    pub fn play_note(&mut self, ch: usize, note: Note) -> bool {
        if ch >= POLYPHONIC_VOICES {
            return false;
        }
        self.channels[ch] = VoiceChannel {
            active: note.freq_hz > 0 && note.duration_ms > 0,
            freq_hz: note.freq_hz,
            remaining_ms: note.duration_ms,
            volume: note.volume.min(self.master_volume),
        };
        true
    }

    pub fn stop_all(&mut self) {
        for c in &mut self.channels {
            *c = VoiceChannel::empty();
        }
    }

    pub fn active_voices(&self) -> usize {
        self.channels.iter().filter(|c| c.active).count()
    }

    pub fn tick_ms(&mut self, dt_ms: u16) {
        for c in &mut self.channels {
            if c.active {
                if c.remaining_ms <= dt_ms {
                    *c = VoiceChannel::empty();
                } else {
                    c.remaining_ms -= dt_ms;
                }
            }
        }
    }

    pub unsafe fn flush_to_hardware(&self) {
        for (idx, ch) in self.channels.iter().enumerate() {
            let reg = WriteOnly::<u32>::new(self.base_addr + idx * 4);
            let packed = if ch.active {
                ((ch.freq_hz as u32) << 16) | ((ch.volume as u32) << 8) | 0x01
            } else {
                0
            };
            unsafe { reg.write(packed) };
        }
        let ctrl = u32::from(self.vibration_on) | (u32::from(self.loudspeaker_on) << 1);
        unsafe { self.ctrl_reg.write(ctrl) };
    }
}

pub const NOKIA_TUNE_4CH: &[Note] = &[
    Note { freq_hz: 659, duration_ms: 120, volume: 6 },
    Note { freq_hz: 587, duration_ms: 120, volume: 6 },
    Note { freq_hz: 370, duration_ms: 240, volume: 6 },
    Note { freq_hz: 415, duration_ms: 240, volume: 6 },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polyphonic_4_voice_synth_limits_and_expiry() {
        let mut s = PolyphonicSynth::new();
        for ch in 0..4 {
            assert!(s.play_note(ch, NOKIA_TUNE_4CH[ch]));
        }
        assert!(!s.play_note(4, NOKIA_TUNE_4CH[0]));
        assert_eq!(s.active_voices(), 4);
        s.tick_ms(120);
        assert_eq!(s.active_voices(), 2);
        s.tick_ms(120);
        assert_eq!(s.active_voices(), 0);
    }
}
