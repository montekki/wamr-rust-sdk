#[unsafe(no_mangle)]
pub extern "C" fn abort() -> ! {
    panic!("abort() called from C code");
}
