use crate::ui::{Palette, CONTENT_Y, LINE_H};
use n6800_drivers::cstn_128::{FontScale, Framebuffer};
use n6800_kernel::timer::{ClockTime, Stopwatch};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrganizerTool {
    Calendar,
    Stopwatch,
    TempConverter,
    CurrencyConverter,
    MeasureConverter,
}

pub struct OrganizerState {
    pub tool: OrganizerTool,
    pub input_val: i32,
}

impl OrganizerState {
    pub const fn new() -> Self {
        Self {
            tool: OrganizerTool::Stopwatch,
            input_val: 25,
        }
    }

    pub fn next_tool(&mut self) {
        self.tool = match self.tool {
            OrganizerTool::Calendar => OrganizerTool::Stopwatch,
            OrganizerTool::Stopwatch => OrganizerTool::TempConverter,
            OrganizerTool::TempConverter => OrganizerTool::CurrencyConverter,
            OrganizerTool::CurrencyConverter => OrganizerTool::MeasureConverter,
            OrganizerTool::MeasureConverter => OrganizerTool::Calendar,
        };
    }

    /// Celsius -> Fahrenheit integer conversion.
    pub fn celsius_to_fahrenheit(&self) -> i32 {
        (self.input_val * 9) / 5 + 32
    }

    /// USD -> EUR (0.92 fixed point, cents).
    pub fn usd_to_eur_cents(&self) -> i32 {
        self.input_val * 92
    }

    /// Kilometers -> Miles (0.621 fixed point, thousandths).
    pub fn km_to_miles_milli(&self) -> i32 {
        self.input_val * 621
    }

    pub fn render(&self, fb: &mut Framebuffer, pal: Palette, _clock: ClockTime, sw: &Stopwatch) {
        match self.tool {
            OrganizerTool::Calendar => {
                fb.draw_str(6, CONTENT_Y + 4, "Calendar 2003", pal.accent, FontScale::Normal);
                fb.draw_str(6, CONTENT_Y + 20, "Mo Tu We Th Fr", pal.fg, FontScale::Normal);
            }
            OrganizerTool::Stopwatch => {
                fb.draw_str(6, CONTENT_Y + 4, "Stopwatch", pal.accent, FontScale::Normal);
                let st = if sw.running { "Running (OK:Stop)" } else { "Paused (OK:Start)" };
                fb.draw_str(6, CONTENT_Y + 20, st, pal.fg, FontScale::Normal);
            }
            OrganizerTool::TempConverter => {
                fb.draw_str(6, CONTENT_Y + 4, "Temp Conv (C->F)", pal.accent, FontScale::Normal);
                fb.draw_str(6, CONTENT_Y + 4 + LINE_H, "25 C = 77 F", pal.fg, FontScale::Normal);
            }
            OrganizerTool::CurrencyConverter => {
                fb.draw_str(6, CONTENT_Y + 4, "Currency Conv.", pal.accent, FontScale::Normal);
                fb.draw_str(6, CONTENT_Y + 4 + LINE_H, "1 USD = 0.92 EUR", pal.fg, FontScale::Normal);
            }
            OrganizerTool::MeasureConverter => {
                fb.draw_str(6, CONTENT_Y + 4, "Measure Conv.", pal.accent, FontScale::Normal);
                fb.draw_str(6, CONTENT_Y + 4 + LINE_H, "km <-> miles", pal.fg, FontScale::Normal);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nokia_6800_converters_math() {
        let org = OrganizerState::new();
        assert_eq!(org.celsius_to_fahrenheit(), 77);
        assert_eq!(org.usd_to_eur_cents(), 2300);
        assert_eq!(org.km_to_miles_milli(), 15525);
    }
}
