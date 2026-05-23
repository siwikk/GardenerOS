#![allow(dead_code)]
use core::arch::asm;

fn sbi_call(eid: usize, fid: usize, arg0: usize, arg1: usize, arg2: usize) -> usize {
    let ret;
    unsafe {
        asm!(
            "ecall",
            in("a0") arg0,
            in("a1") arg1,
            in("a2") arg2,
            in("a7") eid,
            in("a6") fid,
            lateout("a0") ret,
        );
    }
    ret
}

pub fn console_putchar(c: usize) {
    sbi_call(0x01, 0x00, c, 0, 0);
}

pub fn shutdown() -> ! {
    sbi_call(0x08, 0x00, 0, 0, 0);
    loop {}
}
