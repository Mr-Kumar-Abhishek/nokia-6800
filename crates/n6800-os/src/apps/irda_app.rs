use crate::ui::{Palette, CONTENT_Y};
use n6800_drivers::cstn_128::{FontScale, Framebuffer};
use n6800_drivers::irda::IrdaTransceiver;

pub fn render_irda(fb: &mut Framebuffer, pal: Palette, irda: &IrdaTransceiver) {
    fb.draw_str(6, CONTENT_Y + 4, "Infrared (IrDA)", pal.accent, FontScale::Normal);
    let st = if irda.enabled {
        "Active: Listening"
    } else {
        "Standby (Off)"
    };
    fb.draw_str(6, CONTENT_Y + 24, st, pal.fg, FontScale::Normal);
    fb.draw_str(6, CONTENT_Y + 42, "OK: Toggle IrDA", pal.fg, FontScale::Normal);
}
