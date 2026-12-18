use crate::mmio_map;
use n6800_arch::mmio::{ReadOnly, WriteOnly};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopPortAccessory {
    None,
    WiredHeadset,
    DataCable,
}

/// Proprietary Nokia Pop-Port interface (FM antenna headset + data/AT cable).
pub struct PopPortDriver {
    tx_reg: WriteOnly<u32>,
    rx_reg: ReadOnly<u32>,
    status_reg: ReadOnly<u32>,
    pub accessory: PopPortAccessory,
}

impl PopPortDriver {
    pub const fn new() -> Self {
        Self {
            tx_reg: WriteOnly::new(mmio_map::POP_PORT_BASE),
            rx_reg: ReadOnly::new(mmio_map::POP_PORT_BASE + 4),
            status_reg: ReadOnly::new(mmio_map::POP_PORT_BASE + 8),
            accessory: PopPortAccessory::WiredHeadset,
        }
    }

    pub unsafe fn poll_accessory(&mut self) -> PopPortAccessory {
        let st = (unsafe { self.status_reg.read() } >> 4) & 0x03;
        self.accessory = match st {
            1 => PopPortAccessory::WiredHeadset,
            2 => PopPortAccessory::DataCable,
            _ => PopPortAccessory::None,
        };
        self.accessory
    }

    pub unsafe fn read_byte(&self) -> Option<u8> {
        if (unsafe { self.status_reg.read() } & 0x01) != 0 {
            Some((unsafe { self.rx_reg.read() } & 0xFF) as u8)
        } else {
            None
        }
    }

    pub unsafe fn write_bytes(&self, data: &[u8]) {
        for &b in data {
            unsafe { self.tx_reg.write(b as u32) };
        }
    }
}
