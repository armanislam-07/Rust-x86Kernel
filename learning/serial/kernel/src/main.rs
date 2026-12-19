// this is the kernel entry point
//

#![no_std]
#![no_main]

use bootloader_api::{BootInfo, entry_point};

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    kernel::init(boot_info);
    //kernel::println!("init kernel");
    kernel::hlt_loop();
}
