extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct registry {
    pub slot: *mut ::libc::c_void,
    pub level: i64,
}
pub type field = u32;
pub const field_FIELD_SLOT: field = 0;
pub const field_FIELD_LEVEL: field = 1;
pub unsafe fn registry_update_0(
    mut r: *mut registry,
    mut field: field,
    __args: Box<[VaArg]>,
) -> i32 {
    let mut result: i32 = 0;
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    'switch: {
        match { (field as u32) } {
            __v if __v == ((field_FIELD_SLOT as i32) as u32) => {
                (*r).slot = ap.arg::<*mut ::libc::c_void>();
                break 'switch;
            }
            __v if __v == ((field_FIELD_LEVEL as i32) as u32) => {
                (*r).level = ap.arg::<i64>();
                break 'switch;
            }
            _ => {
                result = 1;
                break 'switch;
            }
        }
    };
    return result;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut r: registry = registry {
        slot: std::ptr::null_mut(),
        level: 0_i64,
    };
    let mut payload: i32 = 7;
    assert!(
        ((unsafe {
            registry_update_0(
                (&mut r as *mut registry),
                field_FIELD_SLOT,
                Box::new([(&mut payload as *mut i32).into()]),
            )
        }) == (0))
    );
    assert!(
        ((unsafe {
            registry_update_0(
                (&mut r as *mut registry),
                field_FIELD_LEVEL,
                Box::new([(5_i64).into()]),
            )
        }) == (0))
    );
    assert!(((r.slot) == ((&mut payload as *mut i32) as *mut ::libc::c_void)));
    assert!(((*(r.slot as *mut i32)) == (7)));
    assert!(((r.level) == (5_i64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
