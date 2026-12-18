use crate::mmio_map;
use crate::pop_port::PopPortAccessory;
use n6800_arch::mmio::ReadWrite;

/// Stereo FM Radio driver (87.5 - 108.0 MHz in 100 kHz steps = 875..=1080).
/// Requires Pop-Port wired headset connected to act as antenna.
pub struct FmRadioDriver {
    ctrl_reg: ReadWrite<u32>,
    freq_reg: ReadWrite<u32>,
    pub enabled: bool,
    pub stereo: bool,
    /// Frequency in 0.1 MHz units (e.g. 985 = 98.5 MHz).
    pub freq_tenths_mhz: u16,
    pub presets: [u16; 20],
}

impl FmRadioDriver {
    pub const MIN_FREQ: u16 = 875;
    pub const MAX_FREQ: u16 = 1080;

    pub const fn new() -> Self {
        Self {
            ctrl_reg: ReadWrite::new(mmio_map::FM_RADIO_BASE),
            freq_reg: ReadWrite::new(mmio_map::FM_RADIO_BASE + 4),
            enabled: false,
            stereo: true,
            freq_tenths_mhz: 985,
            presets: [985; 20],
        }
    }

    pub fn set_enabled(&mut self, on: bool, accessory: PopPortAccessory) -> bool {
        if on && accessory != PopPortAccessory::WiredHeadset {
            self.enabled = false;
            return false;
        }
        self.enabled = on;
        true
    }

    pub fn tune(&mut self, freq_tenths_mhz: u16) {
        self.freq_tenths_mhz = freq_tenths_mhz.clamp(Self::MIN_FREQ, Self::MAX_FREQ);
    }

    pub fn step_up(&mut self) {
        self.freq_tenths_mhz = if self.freq_tenths_mhz >= Self::MAX_FREQ {
            Self::MIN_FREQ
        } else {
            self.freq_tenths_mhz + 1
        };
    }

    pub fn step_down(&mut self) {
        self.freq_tenths_mhz = if self.freq_tenths_mhz <= Self::MIN_FREQ {
            Self::MAX_FREQ
        } else {
            self.freq_tenths_mhz - 1
        };
    }

    pub unsafe fn flush_to_hardware(&self) {
        let ctrl = u32::from(self.enabled) | (u32::from(self.stereo) << 1);
        unsafe {
            self.ctrl_reg.write(ctrl);
            self.freq_reg.write(self.freq_tenths_mhz as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fm_radio_requires_headset_antenna_and_tunes() {
        let mut fm = FmRadioDriver::new();
        assert!(!fm.set_enabled(true, PopPortAccessory::None));
        assert!(fm.set_enabled(true, PopPortAccessory::WiredHeadset));
        fm.tune(1080);
        fm.step_up();
        assert_eq!(fm.freq_tenths_mhz, 875);
        fm.step_down();
        assert_eq!(fm.freq_tenths_mhz, 1080);
    }
}
