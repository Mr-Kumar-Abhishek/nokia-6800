#![no_std]
#![no_main]

use core::panic::PanicInfo;

use n6800_arch::Arch;
use n6800_drivers::audio::PolyphonicSynth;
use n6800_drivers::cstn_128::Cstn128Controller;
use n6800_drivers::flash::NorFlashMmio;
use n6800_drivers::gsm::{GsmBand, GsmModem};
use n6800_drivers::pmu::PmuDriver;
use n6800_drivers::pop_port::PopPortDriver;
use n6800_drivers::qwerty_hinge::QwertyHingeDriver;
use n6800_kernel::irq::KernelEvent;
use n6800_os::N6800Os;

static mut KERNEL_OS: N6800Os = N6800Os::new();

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    let lcd = Cstn128Controller::new();
    let mut hinge_kbd = QwertyHingeDriver::new();
    let flash = NorFlashMmio::new();
    let mut modem = GsmModem::new();
    let mut pop_port = PopPortDriver::new();
    let pmu = PmuDriver::new();

    unsafe {
        lcd.init();
        modem.init(GsmBand::Gsm900_1800);
        let _ = modem.read_sim_hardware();
    }

    let os = unsafe { &mut *core::ptr::addr_of_mut!(KERNEL_OS) };
    let _ = os.fs.load_from_flash(&flash);
    os.boot();

    unsafe {
        lcd.flush(&os.fb);
    }

    loop {
        if let Some(h) = unsafe { hinge_kbd.poll_hinge() } {
            let _ = os.events.push(KernelEvent::HingeChanged(h));
        }
        if let Some(ke) = unsafe { hinge_kbd.poll_key() } {
            let _ = os.events.push(KernelEvent::Key(ke));
        }
        let acc = unsafe { pop_port.poll_accessory() };
        if acc != os.accessory {
            let _ = os.events.push(KernelEvent::PopPortChanged(acc));
        }
        if let Some(b) = unsafe { pop_port.read_byte() } {
            if let Some(resp) = os.at.feed_byte(b, &os.modem, &os.battery) {
                unsafe { pop_port.write_bytes(resp.as_bytes()) };
            }
        }
        unsafe {
            os.battery.charging = pmu.is_charging();
        }

        let _ = os.events.push(KernelEvent::Tick(10));
        while let Some(ev) = os.events.pop() {
            os.dispatch_event(ev);
        }

        os.render();
        unsafe {
            lcd.set_brightness(if os.timer.backlight_on {
                os.settings.brightness
            } else {
                0
            });
            lcd.flush(&os.fb);
            os.fm.flush_to_hardware();
            PolyphonicSynth::flush_to_hardware(&os.synth);
        }

        Arch::halt_wait_irq();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    Arch::disable_irqs();
    loop {
        Arch::halt_wait_irq();
    }
}
