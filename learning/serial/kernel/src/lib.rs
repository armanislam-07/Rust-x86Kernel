// this is the initialization
//
#![no_std]

pub mod drivers;

mod panic;

use bootloader_api::BootInfo;

pub fn init(boot_info: &'static mut BootInfo) {
    let mut com = drivers::serial::init();
    drivers::serial::Serialport::write_str(&mut com, "okayyyyyyy\n");
    //drivers::serial::write_str("okaayaayayya\n");
}

pub fn hlt_loop() -> ! {
    loop {
        //arch::cpu::halt();
        x86_64::instructions::hlt();
    }
}
