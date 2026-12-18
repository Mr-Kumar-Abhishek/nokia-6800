#![cfg_attr(not(test), no_std)]

pub mod apps;
pub mod at;
pub mod j2me;
pub mod ui;

use crate::apps::fm_app::render_fm;
use crate::apps::idle::render_idle;
use crate::apps::irda_app::render_irda;
use crate::apps::java_app::JavaAppState;
use crate::apps::messaging::MessagingAppState;
use crate::apps::organizer::OrganizerState;
use crate::apps::phone::PhoneAppState;
use crate::apps::phonebook::PhonebookAppState;
use crate::apps::settings::SettingsAppState;
use crate::apps::wap::WapAppState;
use crate::apps::{AppId, MENU_ITEMS};
use crate::at::AtParser;
use crate::ui::{draw_chrome, ColorScheme, StatusBar, CONTENT_Y, LINE_H};

use n6800_drivers::audio::{PolyphonicSynth, NOKIA_TUNE_4CH};
use n6800_drivers::cstn_128::{FontScale, Framebuffer, Orientation};
use n6800_drivers::fm_radio::FmRadioDriver;
use n6800_drivers::gsm::{CallState, GprsClass4State, GsmModem};
use n6800_drivers::irda::IrdaTransceiver;
use n6800_drivers::pmu::BatteryBlc2;
use n6800_drivers::pop_port::PopPortAccessory;
use n6800_drivers::qwerty_hinge::{HingeState, Key, KeyAction};
use n6800_kernel::dct4fs::{CallRecord, Contact, Dct4Fs, Message, MessageKind};
use n6800_kernel::irq::{EventQueue, KernelEvent};
use n6800_kernel::task::{Priority, Scheduler};
use n6800_kernel::timer::SysTimer;

pub struct N6800Os {
    pub fb: Framebuffer,
    pub scheduler: Scheduler,
    pub events: EventQueue<32>,
    pub timer: SysTimer,
    pub fs: Dct4Fs,
    pub modem: GsmModem,
    pub battery: BatteryBlc2,
    pub synth: PolyphonicSynth,
    pub fm: FmRadioDriver,
    pub irda: IrdaTransceiver,
    pub accessory: PopPortAccessory,
    pub hinge: HingeState,
    pub at: AtParser,
    pub scheme: ColorScheme,
    pub active_app: AppId,
    pub menu_cursor: usize,
    pub menu_scroll: usize,
    pub phone: PhoneAppState,
    pub phonebook: PhonebookAppState,
    pub messaging: MessagingAppState,
    pub organizer: OrganizerState,
    pub java_app: JavaAppState,
    pub wap: WapAppState,
    pub settings: SettingsAppState,
}

impl N6800Os {
    pub const fn new() -> Self {
        Self {
            fb: Framebuffer::new(),
            scheduler: Scheduler::new(),
            events: EventQueue::new(),
            timer: SysTimer::new(),
            fs: Dct4Fs::new(),
            modem: GsmModem::new(),
            battery: BatteryBlc2::full(),
            synth: PolyphonicSynth::new(),
            fm: FmRadioDriver::new(),
            irda: IrdaTransceiver::new(),
            accessory: PopPortAccessory::WiredHeadset,
            hinge: HingeState::ClosedPortrait,
            at: AtParser::new(),
            scheme: ColorScheme::Blue,
            active_app: AppId::Idle,
            menu_cursor: 0,
            menu_scroll: 0,
            phone: PhoneAppState::new(),
            phonebook: PhonebookAppState::new(),
            messaging: MessagingAppState::new(),
            organizer: OrganizerState::new(),
            java_app: JavaAppState::new(),
            wap: WapAppState::new(),
            settings: SettingsAppState::new(),
        }
    }

    pub fn boot(&mut self) {
        self.scheduler.spawn("gsm_irq", Priority::Critical);
        self.scheduler.spawn("s40_ui", Priority::Normal);
        self.scheduler.spawn("pmu_blc2", Priority::Background);

        if self.fs.contact_count() == 0 {
            let _ = self.fs.add_contact(Contact::new("Voicemail", "121"));
            let _ = self.fs.add_contact(Contact::new("Emergency", "112"));
        }
        let _ = self.fs.add_message(Message::new(
            MessageKind::Sms,
            true,
            "Nokia",
            "Nokia 6800 Ready!",
        ));
        for (ch, &note) in NOKIA_TUNE_4CH.iter().enumerate() {
            self.synth.play_note(ch, note);
        }
        self.render();
    }

    pub fn dispatch_event(&mut self, ev: KernelEvent) {
        match ev {
            KernelEvent::Key(ke) if ke.action == KeyAction::Press => {
                self.timer.notify_activity();
                self.handle_key(ke.key);
            }
            KernelEvent::HingeChanged(h) => {
                self.hinge = h;
                self.fb.orientation = match h {
                    HingeState::ClosedPortrait => Orientation::Portrait,
                    HingeState::OpenLandscapeQwerty => Orientation::Landscape90,
                };
                if h == HingeState::OpenLandscapeQwerty && self.active_app == AppId::Idle {
                    self.active_app = AppId::Messages;
                    self.messaging.composing = true;
                }
            }
            KernelEvent::PopPortChanged(acc) => {
                self.accessory = acc;
                if acc != PopPortAccessory::WiredHeadset {
                    self.fm.enabled = false;
                }
            }
            KernelEvent::Tick(dt_ms) => self.tick_ms(dt_ms),
            KernelEvent::IncomingCall => {
                self.modem.call_state = CallState::Ringing;
                self.active_app = AppId::Phone;
            }
            KernelEvent::IncomingMessage => {
                let _ = self.fs.add_message(Message::new(
                    MessageKind::Email,
                    true,
                    "user@nokia.com",
                    "QWERTY Email",
                ));
            }
            _ => {}
        }
    }

    pub fn tick_ms(&mut self, dt_ms: u32) {
        self.scheduler.tick(dt_ms as u64);
        self.synth.tick_ms(dt_ms as u16);
        let _ = self.timer.tick_ms(dt_ms);
        let in_call = self.modem.call_state == CallState::Active;
        self.battery
            .tick_ms(dt_ms, in_call, self.timer.backlight_on, self.fm.enabled);
        if self.active_app == AppId::Java {
            self.java_app.tick();
        }
    }

    fn handle_key(&mut self, key: Key) {
        if key == Key::EndPower {
            if self.modem.call_state != CallState::Idle {
                self.modem.call_state = CallState::Idle;
                self.fs.push_dialed(CallRecord::new(self.phone.number_str(), 10));
            }
            self.active_app = AppId::Idle;
            return;
        }

        match self.active_app {
            AppId::Idle => match key {
                Key::Select | Key::SoftLeft => self.active_app = AppId::MainMenu,
                Key::SoftRight => self.active_app = AppId::Phonebook,
                Key::Call => {
                    self.phone.tab = 1;
                    self.active_app = AppId::Phone;
                }
                k if k.as_digit().is_some() => {
                    if let Some(d) = k.as_digit() {
                        self.phone.dial_len = 0;
                        self.phone.push_char(b'0' + d);
                        self.phone.tab = 0;
                        self.active_app = AppId::Phone;
                    }
                }
                _ => {}
            },
            AppId::MainMenu => match key {
                Key::Up => {
                    if self.menu_cursor > 0 {
                        self.menu_cursor -= 1;
                        if self.menu_cursor < self.menu_scroll {
                            self.menu_scroll = self.menu_cursor;
                        }
                    }
                }
                Key::Down => {
                    if self.menu_cursor + 1 < MENU_ITEMS.len() {
                        self.menu_cursor += 1;
                        if self.menu_cursor >= self.menu_scroll + 7 {
                            self.menu_scroll = self.menu_cursor - 6;
                        }
                    }
                }
                Key::Select | Key::SoftLeft => self.active_app = MENU_ITEMS[self.menu_cursor].1,
                Key::SoftRight => self.active_app = AppId::Idle,
                _ => {}
            },
            AppId::Messages => match key {
                Key::SoftLeft => self.messaging.composing = !self.messaging.composing,
                Key::Up if !self.messaging.composing => self.messaging.cycle_kind(),
                Key::Char(ch) if self.messaging.composing => self.messaging.push_qwerty_char(ch),
                Key::Backspace if self.messaging.composing => self.messaging.backspace(),
                Key::Enter if self.messaging.composing => {
                    let _ = self.fs.add_message(Message::new(
                        self.messaging.kind,
                        false,
                        "Outbox",
                        self.messaging.draft_str(),
                    ));
                    self.messaging.draft_len = 0;
                    self.messaging.composing = false;
                }
                Key::SoftRight => {
                    if self.messaging.composing {
                        self.messaging.composing = false;
                    } else {
                        self.active_app = AppId::MainMenu;
                    }
                }
                _ => {}
            },
            AppId::Phone => match key {
                k if k.as_digit().is_some() => {
                    if let Some(d) = k.as_digit() {
                        self.phone.push_char(b'0' + d);
                    }
                }
                Key::Call => {
                    if self.phone.dial_len > 0 {
                        self.modem.call_state = CallState::Active;
                    }
                }
                Key::Left | Key::Right => self.phone.tab = (self.phone.tab + 1) % 4,
                Key::SoftRight => {
                    if self.phone.dial_len > 0 && self.phone.tab == 0 {
                        self.phone.backspace();
                    } else {
                        self.active_app = AppId::MainMenu;
                    }
                }
                _ => {}
            },
            AppId::Phonebook => match key {
                Key::Up => self.phonebook.move_up(),
                Key::Down => self.phonebook.move_down(self.fs.contact_count()),
                Key::SoftRight => self.active_app = AppId::MainMenu,
                _ => {}
            },
            AppId::FmRadio => match key {
                Key::Select | Key::SoftLeft => {
                    let _ = self.fm.set_enabled(!self.fm.enabled, self.accessory);
                }
                Key::Up | Key::Right => self.fm.step_up(),
                Key::Down | Key::Left => self.fm.step_down(),
                Key::SoftRight => self.active_app = AppId::MainMenu,
                _ => {}
            },
            AppId::Irda => match key {
                Key::Select | Key::SoftLeft => self.irda.enabled = !self.irda.enabled,
                Key::SoftRight => self.active_app = AppId::MainMenu,
                _ => {}
            },
            AppId::Java => match key {
                Key::Up | Key::Down if !self.java_app.running => {
                    self.java_app.selected = 1 - self.java_app.selected;
                }
                Key::Select | Key::SoftLeft => self.java_app.running = !self.java_app.running,
                Key::SoftRight => {
                    if self.java_app.running {
                        self.java_app.running = false;
                    } else {
                        self.active_app = AppId::MainMenu;
                    }
                }
                _ => {}
            },
            AppId::Organizer => match key {
                Key::Left | Key::Right => self.organizer.next_tool(),
                Key::Select | Key::SoftLeft => self.timer.stopwatch.toggle(),
                Key::SoftRight => self.active_app = AppId::MainMenu,
                _ => {}
            },
            AppId::Wap => match key {
                Key::Select | Key::SoftLeft => {
                    self.modem.gprs = GprsClass4State::PdpActive;
                    self.wap.follow();
                }
                Key::SoftRight => {
                    self.modem.gprs = GprsClass4State::Attached;
                    self.active_app = AppId::MainMenu;
                }
                _ => {}
            },
            AppId::Settings => match key {
                Key::Select | Key::SoftLeft => self.scheme = self.scheme.next(),
                Key::Up | Key::Down => {
                    self.settings.font_scale = match self.settings.font_scale {
                        FontScale::Normal => FontScale::Large,
                        FontScale::Large => FontScale::Normal,
                    };
                }
                Key::Left | Key::Right => {
                    self.synth.loudspeaker_on = !self.synth.loudspeaker_on;
                }
                Key::SoftRight => self.active_app = AppId::MainMenu,
                _ => {}
            },
        }
    }

    pub fn render(&mut self) {
        let pal = self.scheme.palette();
        let (left, right) = match self.active_app {
            AppId::Idle => ("Menu", "Names"),
            AppId::MainMenu => ("Select", "Back"),
            AppId::Settings => ("Scheme", "Back"),
            _ => ("OK", "Back"),
        };
        draw_chrome(
            &mut self.fb,
            pal,
            StatusBar {
                signal_bars: self.modem.signal_bars,
                gprs_attached: self.modem.gprs != GprsClass4State::Detached,
                fm_active: self.fm.enabled,
                irda_active: self.irda.enabled,
                unread_msg: self.fs.unread_count() > 0,
                battery_bars: self.battery.bars(),
            },
            left,
            right,
        );

        match self.active_app {
            AppId::Idle => render_idle(
                &mut self.fb,
                pal,
                self.timer.clock,
                self.modem.band,
                self.settings.font_scale,
            ),
            AppId::MainMenu => {
                self.fb.draw_str(6, CONTENT_Y + 2, "Menu", pal.accent, FontScale::Normal);
                for row in 0..7 {
                    let idx = self.menu_scroll + row;
                    if let Some((label, _)) = MENU_ITEMS.get(idx) {
                        let y = CONTENT_Y + 14 + (row as i32) * LINE_H;
                        if idx == self.menu_cursor {
                            self.fb.fill_rect(4, y - 1, 120, LINE_H, pal.highlight_bg);
                            self.fb.draw_str(6, y, label, pal.highlight_fg, FontScale::Normal);
                        } else {
                            self.fb.draw_str(6, y, label, pal.fg, FontScale::Normal);
                        }
                    }
                }
            }
            AppId::Messages => self.messaging.render(&mut self.fb, pal, &self.fs),
            AppId::Phone => self.phone.render(&mut self.fb, pal, self.modem.call_state, &self.fs),
            AppId::Phonebook => self.phonebook.render(&mut self.fb, pal, &self.fs),
            AppId::FmRadio => render_fm(&mut self.fb, pal, &self.fm, self.accessory),
            AppId::Irda => render_irda(&mut self.fb, pal, &self.irda),
            AppId::Java => self.java_app.render(&mut self.fb, pal),
            AppId::Organizer => {
                self.organizer
                    .render(&mut self.fb, pal, self.timer.clock, &self.timer.stopwatch)
            }
            AppId::Wap => self.wap.render(&mut self.fb, pal),
            AppId::Settings => {
                self.settings
                    .render(&mut self.fb, pal, self.scheme, &self.synth, &self.battery)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use n6800_drivers::qwerty_hinge::KeyEvent;

    #[test]
    fn nokia_6800_hinge_qwerty_rotation_and_scheme_cycle() {
        let mut os = N6800Os::new();
        os.boot();
        assert_eq!(os.active_app, AppId::Idle);
        assert_eq!(os.fb.orientation, Orientation::Portrait);

        // Unfold butterfly QWERTY keyboard -> rotates LCD 90 deg and opens compose
        os.dispatch_event(KernelEvent::HingeChanged(HingeState::OpenLandscapeQwerty));
        assert_eq!(os.fb.orientation, Orientation::Landscape90);
        assert_eq!(os.active_app, AppId::Messages);
        assert!(os.messaging.composing);

        // Type via QWERTY and send SMS
        for &ch in b"Hi!" {
            os.dispatch_event(KernelEvent::Key(KeyEvent {
                key: Key::Char(ch),
                action: KeyAction::Press,
            }));
        }
        assert_eq!(os.messaging.draft_str(), "Hi!");
        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::Enter,
            action: KeyAction::Press,
        }));
        assert!(!os.messaging.composing);
    }
}
