use crate::ui::{Palette, CONTENT_Y, LINE_H};
use n6800_drivers::cstn_128::{FontScale, Framebuffer};

pub struct WapCard<'a> {
    pub title: &'a str,
    pub lines: [&'a str; 3],
    pub next_card: usize,
}

pub const WAP_DECKS: &[WapCard<'static>] = &[
    WapCard {
        title: "Nokia WAP 1.2.1",
        lines: ["GPRS Class 4 OK", "1. Series 40", "2. Java MIDlets"],
        next_card: 1,
    },
    WapCard {
        title: "Java MIDP 1.0",
        lines: ["Bounce.jad", "TriplePop.jad", "5MB Shared Mem"],
        next_card: 0,
    },
];

pub struct WapAppState {
    pub card_idx: usize,
}

impl WapAppState {
    pub const fn new() -> Self {
        Self { card_idx: 0 }
    }

    pub fn follow(&mut self) {
        self.card_idx = WAP_DECKS[self.card_idx % WAP_DECKS.len()].next_card;
    }

    pub fn render(&self, fb: &mut Framebuffer, pal: Palette) {
        let card = &WAP_DECKS[self.card_idx % WAP_DECKS.len()];
        fb.draw_str(6, CONTENT_Y + 2, card.title, pal.accent, FontScale::Normal);
        for (i, line) in card.lines.iter().enumerate() {
            fb.draw_str(
                6,
                CONTENT_Y + 18 + (i as i32) * LINE_H,
                line,
                pal.fg,
                FontScale::Normal,
            );
        }
    }
}
