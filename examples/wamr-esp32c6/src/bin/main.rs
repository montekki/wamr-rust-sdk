#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use esp_hal::{clock::CpuClock, main};
use log::{error, info};
use wamr_rust_sdk::{
    function::Function, instance::Instance, module::Module, runtime::Runtime, value::WasmValue,
};

esp_bootloader_esp_idf::esp_app_desc!();

/// WAMR platform output hook — routes WAMR log/debug output through esp-println.
#[unsafe(no_mangle)]
extern "C" fn wamr_esp_hal_write(buf: *const u8, len: u32) -> i32 {
    let s = unsafe { core::slice::from_raw_parts(buf, len as usize) };
    esp_println::Printer::write_bytes(s);
    len as i32
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    error!("panic: {:?}", info);
    loop {}
}

// AOT binary compiled with:
//   wamrc --target=riscv32 --target-abi=ilp32 --cpu=generic \
//         --cpu-features=+m,+a,+c --disable-simd -o add.aot add.wasm
//
// Source wasm:
//   (module
//     (func (export "add") (param i32 i32) (result i32)
//       local.get 0  local.get 1  i32.add))
const AOT_ADD: &[u8] = include_bytes!("../../add.aot");

#[main]
fn main() -> ! {
    esp_alloc::heap_allocator!(size: 200 * 1024);
    esp_println::logger::init_logger_from_env();

    log::info!("Init!");

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    // Optional: register the stack boundary so WAMR can detect Wasm stack overflows.
    // wamr_rust_sdk::sys::register_stack_boundary(stack_start_address);

    info!("Initialising WAMR runtime");

    let runtime = Runtime::builder()
        .use_system_allocator()
        .build()
        .expect("WAMR runtime init failed");

    info!("Loading AOT module");

    let module = Module::from_vec(&runtime, AOT_ADD.to_vec(), "add").expect("Module load failed");

    let instance = Instance::new(&runtime, &module, 8 * 1024).expect("Instance create failed");

    let function = Function::find_export_func(&instance, "add").expect("Function not found");

    let params: Vec<WasmValue> = vec![WasmValue::I32(3), WasmValue::I32(4)];
    let result = function.call(&instance, &params).expect("Call failed");

    match result.first() {
        Some(WasmValue::I32(n)) => info!("add(3, 4) = {}", n),
        other => error!("unexpected result: {:?}", other),
    }

    loop {}
}
