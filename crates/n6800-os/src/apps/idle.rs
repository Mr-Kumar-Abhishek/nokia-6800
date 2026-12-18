use crate::ui::{Palette, CONTENT_Y};
use n6800_drivers::cstn_128::{FontScale, Framebuffer, Orientation, Rgb444};
use n6800_drivers::gsm::GsmBand;
use n6800_drivers::specs::DISPLAY_WIDTH;
use n6800_kernel::timer::ClockTime;

pub fn render_idle(
    fb: &mut Framebuffer,
    pal: Palette,
    clock: ClockTime,
    band: GsmBand,
    font_scale: FontScale,
) {
    for y in CONTENT_Y..114 {
        let g = ((y - CONTENT_Y) / 7).min(15) as u8;
        fb.draw_hline(0, y, DISPLAY_WIDTH as i32, Rgb444::from_rgb4(14 - g / 4, 14 - g / 5, 15));
    }

    fb.draw_str(8, CONTENT_Y + 6, band.label(), pal.accent, FontScale::Normal);

    let mut tbuf = [b'0'; 5];
    tbuf[0] = b'0' + (clock.hour / 10);
    tbuf[1] = b'0' + (clock.hour % 10);
    tbuf[2] = b':';
    tbuf[3] = b'0' + (clock.minute / 10);
    tbuf[4] = b'0' + (clock.minute % 10);
    let tstr = core::str::from_utf8(&tbuf).unwrap_or("12:00");
    fb.draw_str(30, CONTENT_Y + 28, tstr, pal.fg, font_scale);

    let mode_lbl = match fb.orientation {
        Orientation::Portrait => "Portrait Keypad",
        Orientation::Landscape90 => "QWERTY Landscape",
    };
    fb.draw_str(8, CONTENT_Y + 64, mode_lbl, pal.accent, FontScale::Normal);
}
