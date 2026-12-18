/// Nokia DCT-4 (UPP8M / ARM7TDMI) platform metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dct4BootInfo {
    pub cpu_name: &'static str,
    pub flash_base: usize,
    pub flash_bytes: usize,
    pub sram_base: usize,
    pub sram_bytes: usize,
}

pub const DCT4_N6800_INFO: Dct4BootInfo = Dct4BootInfo {
    cpu_name: "Nokia DCT-4 UPP8M (ARM7TDMI)",
    flash_base: 0x0100_0000,
    flash_bytes: 5 * 1024 * 1024,
    sram_base: 0x0000_0000,
    sram_bytes: 256 * 1024,
};

#[cfg(all(target_arch = "arm", not(test)))]
core::arch::global_asm!(
    r#"
.section .vectors, "ax"
.global _start
_start:
    b _dct4_reset
    b _dct4_undef
    b _dct4_swi
    b _dct4_pabort
    b _dct4_dabort
    nop
    b _dct4_irq
    b _dct4_fiq

.section .text.boot, "ax"
_dct4_reset:
    mrs r0, cpsr
    orr r0, r0, #0xC0
    msr cpsr_c, r0
    ldr sp, =__stack_top
    bl  kernel_main
1:
    b   1b

_dct4_undef:
_dct4_swi:
_dct4_pabort:
_dct4_dabort:
_dct4_irq:
_dct4_fiq:
    b .
"#
);

#[inline(always)]
pub fn wait_for_interrupt() {
    core::hint::spin_loop();
}

#[inline(always)]
pub fn disable_irqs() {
    #[cfg(all(target_arch = "arm", not(test)))]
    unsafe {
        core::arch::asm!(
            "mrs {0}, cpsr",
            "orr {0}, {0}, #0x80",
            "msr cpsr_c, {0}",
            out(reg) _,
            options(nomem, nostack)
        );
    }
}

#[inline(always)]
pub fn enable_irqs() {
    #[cfg(all(target_arch = "arm", not(test)))]
    unsafe {
        core::arch::asm!(
            "mrs {0}, cpsr",
            "bic {0}, {0}, #0x80",
            "msr cpsr_c, {0}",
            out(reg) _,
            options(nomem, nostack)
        );
    }
}
