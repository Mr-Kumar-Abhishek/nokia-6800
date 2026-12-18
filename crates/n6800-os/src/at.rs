use n6800_drivers::gsm::GsmModem;
use n6800_drivers::pmu::BatteryBlc2;

/// Pop-Port AT command parser for Nokia 6800.
pub struct AtParser {
    line: [u8; 64],
    len: usize,
}

impl AtParser {
    pub const fn new() -> Self {
        Self {
            line: [0; 64],
            len: 0,
        }
    }

    pub fn feed_byte(&mut self, b: u8, modem: &GsmModem, bat: &BatteryBlc2) -> Option<&'static str> {
        if b == b'\r' || b == b'\n' {
            if self.len == 0 {
                return None;
            }
            let cmd = core::str::from_utf8(&self.line[..self.len]).unwrap_or("");
            let resp = Self::eval(cmd, modem, bat);
            self.len = 0;
            return Some(resp);
        }
        if self.len < self.line.len() {
            self.line[self.len] = b.to_ascii_uppercase();
            self.len += 1;
        }
        None
    }

    pub fn eval(cmd: &str, modem: &GsmModem, bat: &BatteryBlc2) -> &'static str {
        match cmd.trim() {
            "AT" => "\r\nOK\r\n",
            "ATI" => "\r\nNokia 6800 (DCT-4 Rust OS)\r\nOK\r\n",
            "AT+CGMI" => "\r\nNokia\r\nOK\r\n",
            "AT+CGMM" => "\r\n6800\r\nOK\r\n",
            "AT+CPBR=?" => "\r\n+CPBR: (1-300),16,16\r\nOK\r\n",
            "AT+CBC" => {
                if bat.percent() > 50 {
                    "\r\n+CBC: 0,100\r\nOK\r\n"
                } else {
                    "\r\n+CBC: 0,40\r\nOK\r\n"
                }
            }
            "AT+CSQ" => {
                if modem.csq_rssi() >= 18 {
                    "\r\n+CSQ: 30,0\r\nOK\r\n"
                } else {
                    "\r\n+CSQ: 12,0\r\nOK\r\n"
                }
            }
            "AT+CGCLASS?" => "\r\n+CGCLASS: \"B\" (GPRS Class 4)\r\nOK\r\n",
            _ => "\r\nERROR\r\n",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_commands_match_nokia_6800_specs() {
        let m = GsmModem::new();
        let b = BatteryBlc2::full();
        assert_eq!(AtParser::eval("AT+CGMM", &m, &b), "\r\n6800\r\nOK\r\n");
        assert_eq!(
            AtParser::eval("AT+CPBR=?", &m, &b),
            "\r\n+CPBR: (1-300),16,16\r\nOK\r\n"
        );
    }
}
