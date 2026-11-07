//! Example Melon/Pumpkin zip-mod. C ABI only: Pumpkin `dlopen`s this
//! cdylib and never rebuilds the server. Do not tick machines from here.
//!
//! `no_std` so `linux-arm64` packs with rust-lld and no aarch64 sysroot.
//! Keep [`HostVTable`] in lockstep with `pumpkin_mod::cabi::HostVTable`.

#![no_std]

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[repr(C)]
pub struct HostVTable {
    pub abi: u32,
    pub size: u32,
    pub log: unsafe extern "C" fn(*const u8, usize),
    pub register_block: unsafe extern "C" fn(*const u8, usize, *const u8, usize) -> i32,
}

const INIT_OK: i32 = 0;
const INIT_NULL_HOST: i32 = 1;
const INIT_ABI_MISMATCH: i32 = 2;
const INIT_REGISTER_FAILED: i32 = 3;

#[unsafe(no_mangle)]
pub static pumpkin_mod_abi: u32 = 1;

/// Called once after `dlopen`. Return 0 on success.
///
/// # Safety
/// `host` is a process-static vtable from Pumpkin/Melon, valid for the
/// process lifetime. Pointers passed into host functions must stay live
/// for that call only.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pumpkin_mod_init(host: *const HostVTable) -> i32 {
    if host.is_null() {
        return INIT_NULL_HOST;
    }
    // SAFETY: Pumpkin passes a live HostVTable for the process lifetime.
    let host = unsafe { &*host };
    if host.abi != pumpkin_mod_abi {
        return INIT_ABI_MISMATCH;
    }
    let id = b"hello:stealframe";
    let name = b"Stealframe";
    let rc = unsafe {
        (host.register_block)(id.as_ptr(), id.len(), name.as_ptr(), name.len())
    };
    if rc != 0 {
        return INIT_REGISTER_FAILED;
    }
    let msg = b"hello: stealframe ready";
    unsafe { (host.log)(msg.as_ptr(), msg.len()) };
    INIT_OK
}
