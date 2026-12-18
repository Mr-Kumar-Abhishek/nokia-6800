use crate::mmio_map;
use crate::specs::{BATTERY_CAPACITY_MAH, STANDBY_HOURS_MAX, TALK_HOURS_MAX};
use n6800_arch::mmio::ReadOnly;

/// Removable Li-Ion 1000 mAh (BLC-2) battery state.
/// Standby: up to 360 h (~2.78 mA). Talk: up to 7 h (~142.86 mA).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryBlc2 {
    pub charge_uah: u32,
    pub voltage_mv: u16,
    pub charging: bool,
}

impl BatteryBlc2 {
    pub const MAX_CHARGE_UAH: u32 = BATTERY_CAPACITY_MAH * 1000;

    pub const fn full() -> Self {
        Self {
            charge_uah: Self::MAX_CHARGE_UAH,
            voltage_mv: 4200,
            charging: false,
        }
    }

    pub fn percent(&self) -> u8 {
        ((self.charge_uah as u64 * 100) / Self::MAX_CHARGE_UAH as u64).min(100) as u8
    }

    pub fn bars(&self) -> u8 {
        match self.percent() {
            0..=10 => 0,
            11..=35 => 1,
            36..=65 => 2,
            66..=85 => 3,
            _ => 4,
        }
    }

    pub fn standby_hours_remaining(&self) -> u32 {
        (self.charge_uah as u64 * STANDBY_HOURS_MAX as u64 / Self::MAX_CHARGE_UAH as u64) as u32
    }

    pub fn talk_minutes_remaining(&self) -> u32 {
        (self.charge_uah as u64 * (TALK_HOURS_MAX * 60) as u64 / Self::MAX_CHARGE_UAH as u64) as u32
    }

    pub fn tick_ms(&mut self, dt_ms: u32, in_call: bool, backlight_on: bool, fm_on: bool) {
        if self.charging {
            let gain = (400_000u64 * dt_ms as u64) / 3_600_000;
            self.charge_uah = (self.charge_uah + gain.max(1) as u32).min(Self::MAX_CHARGE_UAH);
        } else {
            // Base standby ~2,778 uA (1,000,000 / 360h)
            let mut draw_ua: u64 = 2_778;
            if backlight_on {
                draw_ua += 16_000;
            }
            if fm_on {
                draw_ua += 25_000;
            }
            if in_call {
                // ~142,857 uA (1,000,000 / 7h)
                draw_ua = 142_857;
            }
            let drain = (draw_ua * dt_ms as u64) / 3_600_000;
            self.charge_uah = self.charge_uah.saturating_sub(drain as u32);
        }
        let pct = self.percent() as u16;
        self.voltage_mv = 3300 + (pct * 9);
    }
}

pub struct PmuDriver {
    adc_reg: ReadOnly<u32>,
    charge_reg: ReadOnly<u32>,
}

impl PmuDriver {
    pub const fn new() -> Self {
        Self {
            adc_reg: ReadOnly::new(mmio_map::PMU_BASE),
            charge_reg: ReadOnly::new(mmio_map::PMU_BASE + 4),
        }
    }

    pub unsafe fn is_charging(&self) -> bool {
        (unsafe { self.charge_reg.read() } & 0x01) != 0
    }

    pub unsafe fn read_mv(&self) -> u16 {
        (unsafe { self.adc_reg.read() } & 0xFFFF) as u16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blc2_1000mah_standby_360h_and_talk_7h() {
        let mut b = BatteryBlc2::full();
        assert_eq!(b.standby_hours_remaining(), 360);
        assert_eq!(b.talk_minutes_remaining(), 420);
        b.tick_ms(7 * 3_600 * 1000 / 2, true, false, false);
        assert!((49..=51).contains(&b.percent()));
    }
}
