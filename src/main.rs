#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(os_in_rust::test_runner)]
#![reexport_test_harness_main = "test_main"]

use os_in_rust::println;

#[test_case]
pub fn trivial_assertion() {
    assert!(true);
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello {} World", "my");
    println!();
    #[cfg(test)]
    test_main();
    panic!("ARARAWAAAAARgHHHG");
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("{}", info);
    loop {}
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    os_in_rust::test_panic_handler(info)
}
