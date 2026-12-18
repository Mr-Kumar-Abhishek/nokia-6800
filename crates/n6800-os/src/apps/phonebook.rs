use crate::ui::{Palette, CONTENT_Y, LINE_H};
use n6800_drivers::cstn_128::{FontScale, Framebuffer};
use n6800_kernel::dct4fs::Dct4Fs;

pub struct PhonebookAppState {
    pub cursor: usize,
    pub scroll: usize,
}

impl PhonebookAppState {
    pub const fn new() -> Self {
        Self {
            cursor: 0,
            scroll: 0,
        }
    }

    pub fn move_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            if self.cursor < self.scroll {
                self.scroll = self.cursor;
            }
        }
    }

    pub fn move_down(&mut self, count: usize) {
        if self.cursor + 1 < count {
            self.cursor += 1;
            if self.cursor >= self.scroll + 7 {
                self.scroll = self.cursor - 6;
            }
        }
    }

    pub fn render(&self, fb: &mut Framebuffer, pal: Palette, fs: &Dct4Fs) {
        fb.draw_str(6, CONTENT_Y + 2, "Phonebook (300)", pal.accent, FontScale::Normal);
        let mut shown = 0usize;
        let mut idx = 0usize;
        for c in &fs.contacts {
            if !c.used {
                continue;
            }
            if idx >= self.scroll && shown < 7 {
                let y = CONTENT_Y + 14 + (shown as i32) * LINE_H;
                if idx == self.cursor {
                    fb.fill_rect(4, y - 1, 120, LINE_H, pal.highlight_bg);
                    fb.draw_str(6, y, c.name_str(), pal.highlight_fg, FontScale::Normal);
                } else {
                    fb.draw_str(6, y, c.name_str(), pal.fg, FontScale::Normal);
                }
                shown += 1;
            }
            idx += 1;
        }
    }
}
