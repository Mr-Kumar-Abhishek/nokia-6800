use crate::j2me::{MidpVm, Op};
use crate::ui::{Palette, CONTENT_Y, LINE_H};
use n6800_drivers::cstn_128::{FontScale, Framebuffer};

/// Built-in Java MIDP 1.0 MIDlets (*Bounce* & *Triple Pop*).
pub struct JavaAppState {
    pub selected: usize,
    pub running: bool,
    pub ball_x: i32,
    pub ball_dx: i32,
    pub vm: MidpVm,
}

impl JavaAppState {
    pub const fn new() -> Self {
        Self {
            selected: 0,
            running: false,
            ball_x: 32,
            ball_dx: 3,
            vm: MidpVm::new(),
        }
    }

    pub fn tick(&mut self) {
        if self.running {
            self.ball_x += self.ball_dx;
            if self.ball_x <= 12 || self.ball_x >= 112 {
                self.ball_dx = -self.ball_dx;
            }
        }
    }

    pub fn render(&mut self, fb: &mut Framebuffer, pal: Palette) {
        if !self.running {
            fb.draw_str(6, CONTENT_Y + 4, "Java MIDP 1.0", pal.accent, FontScale::Normal);
            let apps = ["1. Bounce", "2. Triple Pop"];
            for (i, label) in apps.iter().enumerate() {
                let y = CONTENT_Y + 20 + (i as i32) * LINE_H;
                if i == self.selected {
                    fb.fill_rect(4, y - 1, 120, LINE_H, pal.highlight_bg);
                    fb.draw_str(6, y, label, pal.highlight_fg, FontScale::Normal);
                } else {
                    fb.draw_str(6, y, label, pal.fg, FontScale::Normal);
                }
            }
            return;
        }
        let prog = [
            Op::Push(self.ball_x),
            Op::Push(64),
            Op::DrawPixel(0xE22),
            Op::Halt,
        ];
        let _ = self.vm.run(&prog, fb);
        let title = if self.selected == 0 { "MIDlet: Bounce" } else { "MIDlet: TriplePop" };
        fb.draw_str(6, CONTENT_Y + 4, title, pal.accent, FontScale::Normal);
    }
}
