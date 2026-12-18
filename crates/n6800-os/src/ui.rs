use n6800_drivers::cstn_128::{FontScale, Framebuffer, Orientation, Rgb444};
use n6800_drivers::specs::{DISPLAY_HEIGHT, DISPLAY_WIDTH};

/// Nokia 6800 8 changeable color schemes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorScheme {
    Blue = 0,
    Green = 1,
    Red = 2,
    Purple = 3,
    Amber = 4,
    Teal = 5,
    Monochrome = 6,
    Midnight = 7,
}

impl ColorScheme {
    pub const ALL: [Self; 8] = [
        Self::Blue,
        Self::Green,
        Self::Red,
        Self::Purple,
        Self::Amber,
        Self::Teal,
        Self::Monochrome,
        Self::Midnight,
    ];

    pub const fn next(self) -> Self {
        Self::ALL[((self as usize) + 1) % 8]
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Blue => "Blue",
            Self::Green => "Green",
            Self::Red => "Red",
            Self::Purple => "Purple",
            Self::Amber => "Amber",
            Self::Teal => "Teal",
            Self::Monochrome => "Mono",
            Self::Midnight => "Midnight",
        }
    }

    pub const fn palette(self) -> Palette {
        let accent = match self {
            Self::Blue => Rgb444::BLUE,
            Self::Green => Rgb444::GREEN,
            Self::Red => Rgb444::RED,
            Self::Purple => Rgb444::PURPLE,
            Self::Amber => Rgb444::AMBER,
            Self::Teal => Rgb444::TEAL,
            Self::Monochrome => Rgb444::GRAY,
            Self::Midnight => Rgb444::NAVY,
        };
        if matches!(self, Self::Midnight) {
            Palette {
                bg: Rgb444::from_rgb4(1, 1, 2),
                fg: Rgb444::WHITE,
                accent: Rgb444::CYAN,
                bar_bg: Rgb444::NAVY,
                highlight_bg: Rgb444::BLUE,
                highlight_fg: Rgb444::WHITE,
            }
        } else {
            Palette {
                bg: Rgb444::WHITE,
                fg: Rgb444::BLACK,
                accent,
                bar_bg: accent,
                highlight_bg: accent,
                highlight_fg: Rgb444::WHITE,
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Rgb444,
    pub fg: Rgb444,
    pub accent: Rgb444,
    pub bar_bg: Rgb444,
    pub highlight_bg: Rgb444,
    pub highlight_fg: Rgb444,
}

pub const STATUS_H: i32 = 14;
pub const CONTENT_Y: i32 = 15;
pub const SOFTKEY_Y: i32 = 114;
pub const LINE_H: i32 = 12;

pub struct StatusBar {
    pub signal_bars: u8,
    pub gprs_attached: bool,
    pub fm_active: bool,
    pub irda_active: bool,
    pub unread_msg: bool,
    pub battery_bars: u8,
}

pub fn draw_chrome(
    fb: &mut Framebuffer,
    pal: Palette,
    st: StatusBar,
    left: &str,
    right: &str,
) {
    fb.fill(pal.bg);
    fb.fill_rect(0, 0, DISPLAY_WIDTH as i32, STATUS_H, pal.bar_bg);

    for b in 0..5 {
        let h = 2 + b as i32 * 2;
        let col = if b < st.signal_bars {
            Rgb444::WHITE
        } else {
            Rgb444::GRAY
        };
        fb.fill_rect(3 + b as i32 * 3, 11 - h, 2, h, col);
    }

    if st.gprs_attached {
        fb.draw_str(22, 3, "G", Rgb444::YELLOW, FontScale::Normal);
    }
    if st.fm_active {
        fb.draw_str(32, 3, "FM", Rgb444::CYAN, FontScale::Normal);
    }
    if st.irda_active {
        fb.draw_str(48, 3, "IR", Rgb444::WHITE, FontScale::Normal);
    }
    if st.unread_msg {
        fb.draw_str(64, 3, "M", Rgb444::YELLOW, FontScale::Normal);
    }

    let mode = match fb.orientation {
        Orientation::Portrait => "12K",
        Orientation::Landscape90 => "QWT",
    };
    fb.draw_str(78, 3, mode, Rgb444::WHITE, FontScale::Normal);

    fb.draw_rect(104, 3, 18, 8, Rgb444::WHITE);
    fb.fill_rect(122, 5, 2, 4, Rgb444::WHITE);
    for b in 0..4 {
        if b < st.battery_bars {
            fb.fill_rect(106 + b as i32 * 4, 5, 3, 4, Rgb444::GREEN);
        }
    }

    fb.fill_rect(
        0,
        SOFTKEY_Y,
        DISPLAY_WIDTH as i32,
        DISPLAY_HEIGHT as i32 - SOFTKEY_Y,
        pal.bar_bg,
    );
    fb.draw_str(4, SOFTKEY_Y + 3, left, Rgb444::WHITE, FontScale::Normal);
    let rx = (DISPLAY_WIDTH as i32) - (right.len().min(8) as i32) * 6 - 4;
    fb.draw_str(rx.max(70), SOFTKEY_Y + 3, right, Rgb444::WHITE, FontScale::Normal);
}
