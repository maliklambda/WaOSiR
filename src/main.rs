#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(os_in_rust::test_runner)]
#![reexport_test_harness_main = "test_main"]

use os_in_rust::{init, println};

#[test_case]
pub fn trivial_assertion() {
    assert!(true);
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello {} World", "my");
    println!();

    // Initialize IDT
    init();

    // Cause breakpoint exception via int3
    x86_64::instructions::interrupts::int3();

    #[cfg(test)]
    test_main();

    println!("End of _start reached");
    os_in_rust::hlt_loop();
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("{}", info);
    os_in_rust::hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    os_in_rust::test_panic_handler(info)
}
