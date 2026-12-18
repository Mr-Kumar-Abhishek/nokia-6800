use crate::ui::{Palette, CONTENT_Y, LINE_H};
use n6800_drivers::cstn_128::{FontScale, Framebuffer};
use n6800_kernel::dct4fs::{Dct4Fs, MessageKind, MSG_BODY_MAX};

pub struct MessagingAppState {
    pub kind: MessageKind,
    pub composing: bool,
    pub cursor: usize,
    pub draft: [u8; MSG_BODY_MAX],
    pub draft_len: usize,
}

impl MessagingAppState {
    pub const fn new() -> Self {
        Self {
            kind: MessageKind::Sms,
            composing: false,
            cursor: 0,
            draft: [0; MSG_BODY_MAX],
            draft_len: 0,
        }
    }

    pub fn push_qwerty_char(&mut self, ch: u8) {
        if self.draft_len < self.draft.len() {
            self.draft[self.draft_len] = ch;
            self.draft_len += 1;
        }
    }

    pub fn backspace(&mut self) {
        if self.draft_len > 0 {
            self.draft_len -= 1;
        }
    }

    pub fn draft_str(&self) -> &str {
        core::str::from_utf8(&self.draft[..self.draft_len]).unwrap_or("")
    }

    pub fn cycle_kind(&mut self) {
        self.kind = match self.kind {
            MessageKind::Sms => MessageKind::Mms,
            MessageKind::Mms => MessageKind::Email,
            MessageKind::Email => MessageKind::Sms,
        };
    }

    pub fn render(&self, fb: &mut Framebuffer, pal: Palette, fs: &Dct4Fs) {
        let title = match self.kind {
            MessageKind::Sms => "SMS (QWERTY)",
            MessageKind::Mms => "MMS Composer",
            MessageKind::Email => "Email (POP3)",
        };
        fb.draw_str(6, CONTENT_Y + 2, title, pal.accent, FontScale::Normal);
        if self.composing {
            fb.draw_rect(4, CONTENT_Y + 14, 120, 72, pal.accent);
            fb.draw_str(8, CONTENT_Y + 18, self.draft_str(), pal.fg, FontScale::Normal);
            return;
        }
        let mut row = 0usize;
        for m in &fs.messages {
            if m.used && row < 7 {
                let y = CONTENT_Y + 14 + (row as i32) * LINE_H;
                if row == self.cursor {
                    fb.fill_rect(4, y - 1, 120, LINE_H, pal.highlight_bg);
                    fb.draw_str(6, y, m.peer_str(), pal.highlight_fg, FontScale::Normal);
                } else {
                    fb.draw_str(6, y, m.peer_str(), pal.fg, FontScale::Normal);
                }
                row += 1;
            }
        }
    }
}
