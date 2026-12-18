use crate::mmio_map;
use n6800_arch::mmio::ReadOnly;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HingeState {
    ClosedPortrait,
    OpenLandscapeQwerty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Num0,
    Num1,
    Num2,
    Num3,
    Num4,
    Num5,
    Num6,
    Num7,
    Num8,
    Num9,
    Star,
    Hash,
    SoftLeft,
    SoftRight,
    Up,
    Down,
    Left,
    Right,
    Select,
    Call,
    EndPower,
    /// Fold-out butterfly QWERTY character key (ASCII).
    Char(u8),
    Enter,
    Backspace,
    Shift,
}

impl Key {
    pub fn as_digit(self) -> Option<u8> {
        match self {
            Key::Num0 => Some(0),
            Key::Num1 => Some(1),
            Key::Num2 => Some(2),
            Key::Num3 => Some(3),
            Key::Num4 => Some(4),
            Key::Num5 => Some(5),
            Key::Num6 => Some(6),
            Key::Num7 => Some(7),
            Key::Num8 => Some(8),
            Key::Num9 => Some(9),
            Key::Char(b'0'..=b'9') => {
                if let Key::Char(c) = self {
                    Some(c - b'0')
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn from_scancode(code: u8) -> Option<Self> {
        match code {
            0x00 => Some(Key::Num0),
            0x01 => Some(Key::Num1),
            0x02 => Some(Key::Num2),
            0x03 => Some(Key::Num3),
            0x04 => Some(Key::Num4),
            0x05 => Some(Key::Num5),
            0x06 => Some(Key::Num6),
            0x07 => Some(Key::Num7),
            0x08 => Some(Key::Num8),
            0x09 => Some(Key::Num9),
            0x0A => Some(Key::Star),
            0x0B => Some(Key::Hash),
            0x10 => Some(Key::SoftLeft),
            0x11 => Some(Key::SoftRight),
            0x12 => Some(Key::Up),
            0x13 => Some(Key::Down),
            0x14 => Some(Key::Left),
            0x15 => Some(Key::Right),
            0x16 => Some(Key::Select),
            0x17 => Some(Key::Call),
            0x18 => Some(Key::EndPower),
            0x19 => Some(Key::Enter),
            0x1A => Some(Key::Backspace),
            0x1B => Some(Key::Shift),
            0x20..=0x7E => Some(Key::Char(code)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    Press,
    Release,
    LongPress,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: Key,
    pub action: KeyAction,
}

pub struct QwertyHingeDriver {
    key_status: ReadOnly<u32>,
    key_code: ReadOnly<u32>,
    hinge_reg: ReadOnly<u32>,
    last_hinge: HingeState,
    last_code: Option<u8>,
}

impl QwertyHingeDriver {
    pub const fn new() -> Self {
        Self {
            key_status: ReadOnly::new(mmio_map::KEYPAD_BASE),
            key_code: ReadOnly::new(mmio_map::KEYPAD_BASE + 4),
            hinge_reg: ReadOnly::new(mmio_map::HINGE_BASE),
            last_hinge: HingeState::ClosedPortrait,
            last_code: None,
        }
    }

    pub unsafe fn poll_hinge(&mut self) -> Option<HingeState> {
        let open = (unsafe { self.hinge_reg.read() } & 0x01) != 0;
        let state = if open {
            HingeState::OpenLandscapeQwerty
        } else {
            HingeState::ClosedPortrait
        };
        if state != self.last_hinge {
            self.last_hinge = state;
            Some(state)
        } else {
            None
        }
    }

    pub unsafe fn poll_key(&mut self) -> Option<KeyEvent> {
        let st = unsafe { self.key_status.read() };
        if (st & 0x01) == 0 {
            if let Some(prev) = self.last_code.take() {
                return Key::from_scancode(prev).map(|key| KeyEvent {
                    key,
                    action: KeyAction::Release,
                });
            }
            return None;
        }
        let code = (unsafe { self.key_code.read() } & 0xFF) as u8;
        if self.last_code == Some(code) {
            return None;
        }
        self.last_code = Some(code);
        Key::from_scancode(code).map(|key| KeyEvent {
            key,
            action: KeyAction::Press,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qwerty_and_numeric_scancodes() {
        assert_eq!(Key::from_scancode(0x05), Some(Key::Num5));
        assert_eq!(Key::from_scancode(b'q'), Some(Key::Char(b'q')));
        assert_eq!(Key::Char(b'7').as_digit(), Some(7));
        assert_eq!(Key::Num3.as_digit(), Some(3));
        assert_eq!(Key::from_scancode(0x19), Some(Key::Enter));
    }
}
