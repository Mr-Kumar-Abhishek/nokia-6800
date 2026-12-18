use crate::ui::{Palette, CONTENT_Y, LINE_H};
use n6800_drivers::cstn_128::{FontScale, Framebuffer};
use n6800_drivers::gsm::CallState;
use n6800_kernel::dct4fs::Dct4Fs;

pub struct PhoneAppState {
    pub dial_buf: [u8; 16],
    pub dial_len: usize,
    pub tab: u8, // 0=Dial, 1=Dialed(10), 2=Received(10), 3=Missed(10)
}

impl PhoneAppState {
    pub const fn new() -> Self {
        Self {
            dial_buf: [0; 16],
            dial_len: 0,
            tab: 0,
        }
    }

    pub fn push_char(&mut self, ch: u8) {
        if self.dial_len < self.dial_buf.len() {
            self.dial_buf[self.dial_len] = ch;
            self.dial_len += 1;
        }
    }

    pub fn backspace(&mut self) {
        if self.dial_len > 0 {
            self.dial_len -= 1;
        }
    }

    pub fn number_str(&self) -> &str {
        core::str::from_utf8(&self.dial_buf[..self.dial_len]).unwrap_or("")
    }

    pub fn render(&self, fb: &mut Framebuffer, pal: Palette, call: CallState, fs: &Dct4Fs) {
        if call == CallState::Active || call == CallState::Dialing {
            fb.draw_str(6, CONTENT_Y + 8, "In Call", pal.accent, FontScale::Normal);
            fb.draw_str(6, CONTENT_Y + 26, self.number_str(), pal.fg, FontScale::Normal);
            return;
        }
        match self.tab {
            0 => {
                fb.draw_str(6, CONTENT_Y + 4, "Dial Number:", pal.accent, FontScale::Normal);
                fb.draw_rect(6, CONTENT_Y + 20, 116, 16, pal.accent);
                fb.draw_str(10, CONTENT_Y + 24, self.number_str(), pal.fg, FontScale::Normal);
            }
            1 => {
                fb.draw_str(6, CONTENT_Y + 2, "Dialed (10)", pal.accent, FontScale::Normal);
                for i in 0..6 {
                    if fs.dialed[i].used {
                        fb.draw_str(6, CONTENT_Y + 14 + (i as i32) * LINE_H, fs.dialed[i].number_str(), pal.fg, FontScale::Normal);
                    }
                }
            }
            2 => {
                fb.draw_str(6, CONTENT_Y + 2, "Received (10)", pal.accent, FontScale::Normal);
                for i in 0..6 {
                    if fs.received[i].used {
                        fb.draw_str(6, CONTENT_Y + 14 + (i as i32) * LINE_H, fs.received[i].number_str(), pal.fg, FontScale::Normal);
                    }
                }
            }
            _ => {
                fb.draw_str(6, CONTENT_Y + 2, "Missed (10)", pal.accent, FontScale::Normal);
                for i in 0..6 {
                    if fs.missed[i].used {
                        fb.draw_str(6, CONTENT_Y + 14 + (i as i32) * LINE_H, fs.missed[i].number_str(), pal.fg, FontScale::Normal);
                    }
                }
            }
        }
    }
}
