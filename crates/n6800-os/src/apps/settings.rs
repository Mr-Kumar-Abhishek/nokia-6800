use crate::ui::{ColorScheme, Palette, CONTENT_Y, LINE_H};
use n6800_drivers::audio::PolyphonicSynth;
use n6800_drivers::cstn_128::{FontScale, Framebuffer};
use n6800_drivers::pmu::BatteryBlc2;

pub struct SettingsAppState {
    pub brightness: u8,
    pub font_scale: FontScale,
}

impl SettingsAppState {
    pub const fn new() -> Self {
        Self {
            brightness: 12,
            font_scale: FontScale::Normal,
        }
    }

    pub fn render(
        &self,
        fb: &mut Framebuffer,
        pal: Palette,
        scheme: ColorScheme,
        synth: &PolyphonicSynth,
        _bat: &BatteryBlc2,
    ) {
        fb.draw_str(6, CONTENT_Y + 2, "6800 Settings", pal.accent, FontScale::Normal);
        fb.draw_str(6, CONTENT_Y + 2 + LINE_H, "Scheme (1/8):", pal.fg, FontScale::Normal);
        fb.draw_str(6, CONTENT_Y + 2 + 2 * LINE_H, scheme.label(), pal.highlight_bg, FontScale::Normal);
        let font_lbl = match self.font_scale {
            FontScale::Normal => "Font: Normal",
            FontScale::Large => "Font: Large",
        };
        fb.draw_str(6, CONTENT_Y + 2 + 3 * LINE_H, font_lbl, pal.fg, FontScale::Normal);
        let spk_lbl = if synth.loudspeaker_on {
            "Speaker: ON"
        } else {
            "Speaker: OFF"
        };
        fb.draw_str(6, CONTENT_Y + 2 + 4 * LINE_H, spk_lbl, pal.fg, FontScale::Normal);
        fb.draw_str(6, CONTENT_Y + 2 + 5 * LINE_H, "Mem: 5MB NoSD", pal.fg, FontScale::Normal);
        fb.draw_str(6, CONTENT_Y + 2 + 6 * LINE_H, "Bat: 1000mAh BLC2", pal.fg, FontScale::Normal);
    }
}
