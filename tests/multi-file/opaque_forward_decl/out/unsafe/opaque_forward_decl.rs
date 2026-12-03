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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct container {
    pub p: *mut opaque,
    pub x: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: container = container {
        p: std::ptr::null_mut(),
        x: 42,
    };
    (unsafe { touch_0((&mut c as *mut container)) });
    assert!(((c.x) == (42)));
    assert!(((c.p).is_null()));
    return 0;
}
pub unsafe fn touch_0(mut c: *mut container) {}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct opaque;
impl libcc2rs::overload::ConversionsUnsafe for opaque {
    fn table() -> libcc2rs::overload::Table<*mut ::std::ffi::c_void> {
        libcc2rs::overload::Table {
            id: ::std::any::TypeId::of::<opaque>(),
            name: "opaque",
            arithmetic: None,
            storage: || Box::into_raw(Box::new(opaque)).cast(),
            release: |ptr| drop(unsafe { Box::from_raw(ptr.cast::<opaque>()) }),
            copy: |_, _| {},
            move_from: |_, _| {},
            constructors: vec![],
            conversion_functions: vec![],
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
