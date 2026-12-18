use n6800_drivers::cstn_128::{Framebuffer, Rgb444};

/// Minimal Java MIDP 1.0 stack bytecode VM for Nokia 6800 MIDlets (*Bounce*, *Triple Pop*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Push(i32),
    Add,
    Sub,
    Mul,
    DrawPixel(u16),
    Halt,
}

pub struct MidpVm {
    stack: [i32; 16],
    sp: usize,
    pub halted: bool,
}

impl MidpVm {
    pub const fn new() -> Self {
        Self {
            stack: [0; 16],
            sp: 0,
            halted: false,
        }
    }

    fn push(&mut self, v: i32) {
        if self.sp < self.stack.len() {
            self.stack[self.sp] = v;
            self.sp += 1;
        }
    }

    fn pop(&mut self) -> i32 {
        if self.sp > 0 {
            self.sp -= 1;
            self.stack[self.sp]
        } else {
            0
        }
    }

    pub fn run(&mut self, code: &[Op], fb: &mut Framebuffer) -> Option<i32> {
        self.sp = 0;
        self.halted = false;
        for &op in code {
            match op {
                Op::Push(v) => self.push(v),
                Op::Add => {
                    let b = self.pop();
                    let a = self.pop();
                    self.push(a.saturating_add(b));
                }
                Op::Sub => {
                    let b = self.pop();
                    let a = self.pop();
                    self.push(a.saturating_sub(b));
                }
                Op::Mul => {
                    let b = self.pop();
                    let a = self.pop();
                    self.push(a.saturating_mul(b));
                }
                Op::DrawPixel(col) => {
                    let y = self.pop();
                    let x = self.pop();
                    fb.set_pixel(x, y, Rgb444(col));
                }
                Op::Halt => {
                    self.halted = true;
                    break;
                }
            }
        }
        if self.sp > 0 {
            Some(self.stack[self.sp - 1])
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midp_vm_executes_arithmetic_and_draw() {
        let mut vm = MidpVm::new();
        let mut fb = Framebuffer::new();
        let prog = [
            Op::Push(10),
            Op::Push(20),
            Op::Add,
            Op::Push(30),
            Op::Push(40),
            Op::DrawPixel(0xF00),
            Op::Halt,
        ];
        assert_eq!(vm.run(&prog, &mut fb), Some(30));
        assert!(vm.halted);
        assert_eq!(fb.get_raw_pixel(30, 40), Rgb444(0xF00));
    }
}
