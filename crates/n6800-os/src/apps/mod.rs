pub mod fm_app;
pub mod idle;
pub mod irda_app;
pub mod java_app;
pub mod messaging;
pub mod organizer;
pub mod phone;
pub mod phonebook;
pub mod settings;
pub mod wap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppId {
    Idle,
    MainMenu,
    Messages,
    Phone,
    Phonebook,
    FmRadio,
    Irda,
    Java,
    Organizer,
    Wap,
    Settings,
}

pub const MENU_ITEMS: &[(&str, AppId)] = &[
    ("Messages (QWERTY)", AppId::Messages),
    ("Call Register", AppId::Phone),
    ("Phonebook (300)", AppId::Phonebook),
    ("FM Radio (Stereo)", AppId::FmRadio),
    ("Infrared (IrDA)", AppId::Irda),
    ("Java MIDP Games", AppId::Java),
    ("Organizer", AppId::Organizer),
    ("WAP 1.2.1", AppId::Wap),
    ("Settings", AppId::Settings),
];
