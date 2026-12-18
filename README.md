# Nokia 6800 Bare-Metal Rust OS (`nokia-6800`)

**Project Page:** [https://mr-kumar-abhishek.github.io/nokia-6800/](https://mr-kumar-abhishek.github.io/nokia-6800/)  
**COCOMO II.2000 Report:** [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md) · [Web Report](https://mr-kumar-abhishek.github.io/nokia-6800/cocomo.html)

A freestanding `#![no_std]` `#![no_main]` operating system kernel and firmware image written in Rust (zero external crates) modeled on the **Nokia 6800** specifications from [`https://devicebeast.com/phones/6800`](https://devicebeast.com/phones/6800).

## Target Specifications

| Subsystem | Nokia 6800 Specification | Rust OS Implementation |
|---|---|---|
| **Platform / CPU** | Nokia DCT-4 (Series 40, ARM7TDMI) | Freestanding `#![no_std]` `#![no_main]` boot & linkers (`aarch64.ld` & `armv4t_dct4.ld`) |
| **Display** | CSTN LCD, **128 × 128** px (8 lines), **4,096 colors**, brightness, **8 color schemes**, dynamic font size, auto-rotating landscape | `n6800-drivers::cstn_128`: `Rgb444` 12-bit framebuffer, `Portrait`/`Landscape90` rotation, `FontScale` |
| **Keyboard** | Fold-out **QWERTY butterfly keyboard** + 12-key numeric + 4-way scroll | `n6800-drivers::qwerty_hinge`: hinge hall-sensor + dual-mode keypad & QWERTY key events |
| **Memory & Storage** | ~**5 MB** internal NOR flash, **no** card slot; **300** contacts; **10/10/10** call logs | `n6800-kernel::dct4fs`: CRC32 flash store enforcing exact quotas |
| **Network & SIM** | 2G **GSM 900/1800** (850/1900), **GPRS Class 4**, Mini-SIM | `n6800-drivers::gsm`: baseband UART & Mini-SIM ISO-7816 |
| **Audio & Radio** | **Loudspeaker**, **4-voice polyphonic** & mono ringtones, vibration, **Stereo FM Radio** | `n6800-drivers::{audio,fm_radio}` (87.5–108.0 MHz, 20 presets, Pop-Port headset antenna) |
| **Connectivity** | **IrDA** infrared + **Pop-Port** (headset/FM antenna, data/AT) | `n6800-drivers::{irda,pop_port}` + `n6800-os::at` |
| **Battery** | Removable **Li-Ion 1000 mAh (BLC-2)** (up to **360 h** standby, **7 h** talk) | `n6800-drivers::pmu`: `BatteryBlc2` discharge/charge model |
| **Apps & Java** | SMS, **MMS**, **Email**, **WAP 1.2.1**, **Java MIDP 1.0** (*Bounce*, *Triple Pop*), Organizer, **Stopwatch**, **Converters** | `n6800-os::{j2me,apps}` |

## Build & Verify

```bash
make test
make size
readelf -h -l -S target/release/n6800-os
```
