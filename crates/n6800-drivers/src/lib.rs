#![cfg_attr(not(test), no_std)]

pub mod audio;
pub mod cstn_128;
pub mod flash;
pub mod fm_radio;
pub mod gsm;
pub mod irda;
pub mod pmu;
pub mod pop_port;
pub mod qwerty_hinge;

/// Nokia 6800 Hardware & Feature Specifications (from devicebeast.com/phones/6800).
pub mod specs {
    pub const DEVICE_NAME: &str = "Nokia 6800";
    pub const MANUFACTURER: &str = "Nokia";
    pub const PLATFORM: &str = "DCT-4 Series 40";
    pub const ANNOUNCED_YEAR: u16 = 2003;

    // Display: CSTN, 4,096 colors (12-bit), 128 x 128 px, 8 lines, 8 color schemes
    pub const DISPLAY_WIDTH: usize = 128;
    pub const DISPLAY_HEIGHT: usize = 128;
    pub const COLOR_DEPTH_BITS: u8 = 12;
    pub const COLOR_COUNT: usize = 4096;
    pub const TEXT_LINES: usize = 8;
    pub const COLOR_SCHEMES: usize = 8;

    // Memory & Storage: ~5 MB internal flash, NO memory card slot
    pub const INTERNAL_FLASH_BYTES: usize = 5 * 1024 * 1024;
    pub const FLASH_SECTOR_BYTES: usize = 4096;
    pub const FLASH_SECTOR_COUNT: usize = INTERNAL_FLASH_BYTES / FLASH_SECTOR_BYTES;
    pub const HAS_CARD_SLOT: bool = false;

    // Quotas
    pub const PHONEBOOK_CAPACITY: usize = 300;
    pub const CALL_LOG_DIALED: usize = 10;
    pub const CALL_LOG_RECEIVED: usize = 10;
    pub const CALL_LOG_MISSED: usize = 10;
    pub const FM_PRESET_CAPACITY: usize = 20;

    // Sound: 4-voice polyphonic + mono, loudspeaker, vibration, no 3.5mm jack
    pub const POLYPHONIC_VOICES: usize = 4;
    pub const HAS_LOUDSPEAKER: bool = true;
    pub const HAS_35MM_JACK: bool = false;

    // Connectivity & Multimedia
    pub const GPRS_CLASS: u8 = 4;
    pub const HAS_EDGE: bool = false;
    pub const HAS_WIFI: bool = false;
    pub const HAS_BLUETOOTH: bool = false;
    pub const HAS_IRDA: bool = true;
    pub const HAS_FM_RADIO: bool = true;
    pub const HAS_GPS: bool = false;
    pub const HAS_CAMERA: bool = false;
    pub const HAS_JAVA_MIDP: bool = true;

    // Battery: Removable Li-Ion 1000 mAh (BLC-2), up to 360 h standby, up to 7 h talk
    pub const BATTERY_CAPACITY_MAH: u32 = 1000;
    pub const STANDBY_HOURS_MAX: u32 = 360;
    pub const TALK_HOURS_MAX: u32 = 7;
}

/// Memory-mapped I/O peripheral base addresses for the Nokia 6800 target.
pub mod mmio_map {
    pub const LCD_BASE: usize = 0x4800_0000;
    pub const KEYPAD_BASE: usize = 0x4800_1000;
    pub const HINGE_BASE: usize = 0x4800_1800;
    pub const FLASH_BASE: usize = 0x4800_2000;
    pub const GSM_UART_BASE: usize = 0x4800_3000;
    pub const SIM_BASE: usize = 0x4800_4000;
    pub const AUDIO_BASE: usize = 0x4800_5000;
    pub const FM_RADIO_BASE: usize = 0x4800_5800;
    pub const POP_PORT_BASE: usize = 0x4800_6000;
    pub const IRDA_BASE: usize = 0x4800_6800;
    pub const PMU_BASE: usize = 0x4800_7000;
}
