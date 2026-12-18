use crate::ui::{Palette, CONTENT_Y};
use n6800_drivers::cstn_128::{FontScale, Framebuffer};
use n6800_drivers::fm_radio::FmRadioDriver;
use n6800_drivers::pop_port::PopPortAccessory;

pub fn render_fm(fb: &mut Framebuffer, pal: Palette, fm: &FmRadioDriver, acc: PopPortAccessory) {
    fb.draw_str(6, CONTENT_Y + 4, "Stereo FM Radio", pal.accent, FontScale::Normal);
    if acc != PopPortAccessory::WiredHeadset {
        fb.draw_str(6, CONTENT_Y + 24, "Connect Headset", pal.fg, FontScale::Normal);
        fb.draw_str(6, CONTENT_Y + 38, "(Pop-Port Ant)", pal.fg, FontScale::Normal);
        return;
    }
    let st = if fm.enabled { "ON (Stereo)" } else { "OFF" };
    fb.draw_str(6, CONTENT_Y + 20, st, pal.fg, FontScale::Normal);
    let mut fbuf = [b' '; 9];
    let whole = fm.freq_tenths_mhz / 10;
    let frac = (fm.freq_tenths_mhz % 10) as u8;
    fbuf[0] = if whole >= 100 { b'1' } else { b' ' };
    fbuf[1] = b'0' + ((whole / 10) % 10) as u8;
    fbuf[2] = b'0' + (whole % 10) as u8;
    fbuf[3] = b'.';
    fbuf[4] = b'0' + frac;
    fbuf[5] = b' ';
    fbuf[6] = b'M';
    fbuf[7] = b'H';
    fbuf[8] = b'z';
    let s = core::str::from_utf8(&fbuf).unwrap_or(" 98.5 MHz");
    fb.draw_str(18, CONTENT_Y + 42, s, pal.accent, FontScale::Large);
}
