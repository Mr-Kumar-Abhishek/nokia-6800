use crate::mmio_map;
use n6800_arch::mmio::{ReadOnly, ReadWrite, WriteOnly};

/// Infrared (IrDA SIR) transceiver driver for beaming contacts/notes.
pub struct IrdaTransceiver {
    tx_reg: WriteOnly<u32>,
    rx_reg: ReadOnly<u32>,
    status_reg: ReadOnly<u32>,
    ctrl_reg: ReadWrite<u32>,
    pub enabled: bool,
}

impl IrdaTransceiver {
    pub const fn new() -> Self {
        Self {
            tx_reg: WriteOnly::new(mmio_map::IRDA_BASE),
            rx_reg: ReadOnly::new(mmio_map::IRDA_BASE + 4),
            status_reg: ReadOnly::new(mmio_map::IRDA_BASE + 8),
            ctrl_reg: ReadWrite::new(mmio_map::IRDA_BASE + 12),
            enabled: false,
        }
    }

    pub unsafe fn set_enabled(&mut self, on: bool) {
        self.enabled = on;
        unsafe { self.ctrl_reg.write(u32::from(on)) };
    }

    pub unsafe fn send_frame(&self, payload: &[u8]) {
        if !self.enabled {
            return;
        }
        unsafe {
            self.tx_reg.write(0xC0); // SIR BOF
            self.tx_reg.write((payload.len().min(255)) as u32);
            for &b in payload.iter().take(255) {
                self.tx_reg.write(b as u32);
            }
            self.tx_reg.write(0xC1); // SIR EOF
        }
    }

    pub unsafe fn recv_byte(&self) -> Option<u8> {
        if (unsafe { self.status_reg.read() } & 0x01) != 0 {
            Some((unsafe { self.rx_reg.read() } & 0xFF) as u8)
        } else {
            None
        }
    }

    /// Pack a short vCard/note payload into a framed IrDA buffer `[0xC0, len, ...data, 0xC1]`.
    pub fn pack_vcard_frame<'a>(name: &str, number: &str, out: &'a mut [u8; 64]) -> &'a [u8] {
        let mut idx = 2usize;
        for &b in name.as_bytes() {
            if idx < 61 {
                out[idx] = b;
                idx += 1;
            }
        }
        if idx < 61 {
            out[idx] = b':';
            idx += 1;
        }
        for &b in number.as_bytes() {
            if idx < 62 {
                out[idx] = b;
                idx += 1;
            }
        }
        let plen = idx - 2;
        out[0] = 0xC0;
        out[1] = plen as u8;
        out[idx] = 0xC1;
        &out[..=idx]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn irda_packs_vcard_frame() {
        let mut buf = [0u8; 64];
        let frame = IrdaTransceiver::pack_vcard_frame("Kai", "5550100", &mut buf);
        assert_eq!(frame[0], 0xC0);
        assert_eq!(frame[1], 11);
        assert_eq!(frame[frame.len() - 1], 0xC1);
        assert_eq!(&frame[2..13], b"Kai:5550100");
    }
}
