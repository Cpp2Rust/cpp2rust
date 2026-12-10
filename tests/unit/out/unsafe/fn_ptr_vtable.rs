#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Vtable {
    pub create: Option<unsafe fn(i32) -> *mut ::libc::c_void>,
    pub get: Option<unsafe fn(*mut ::libc::c_void) -> i32>,
    pub destroy: Option<unsafe fn(*mut ::libc::c_void)>,
}
pub static mut storage_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut storage_0))
        });
        __static
    }
});
pub unsafe fn int_create_1(mut val: i32) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut storage_0)) = val;
    return ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut storage_0)) as *mut i32)
        as *mut ::libc::c_void);
}
pub unsafe fn int_get_2(mut p: *mut ::libc::c_void) -> i32 {
    return (*(p as *mut i32));
}
pub unsafe fn int_destroy_3(mut p: *mut ::libc::c_void) {
    (*(p as *mut i32)) = 0;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut vt: Vtable = Vtable {
        create: Some(int_create_1),
        get: Some(int_get_2),
        destroy: Some(int_destroy_3),
    };
    assert!(!((vt.create).is_none()));
    assert!(!((vt.get).is_none()));
    assert!(!((vt.destroy).is_none()));
    let mut obj: *mut ::libc::c_void = (vt.create).unwrap()(42);
    assert!((((vt.get).unwrap()(obj,)) == (42)));
    (vt.destroy).unwrap()(obj);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut storage_0)) == (0)));
    (vt.get) = None;
    assert!((vt.get).is_none());
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const storage_0);
}
