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
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct Tracker {
    pub tag: i32,
}
impl Tracker {
    pub unsafe fn constructor_1(this: *mut Self, mut tag: i32) {
        (&raw mut (*this).tag).write(tag);
        libc::printf(c"construct %d\n".as_ptr() as *const libc::c_char, (tag));
    }
}
impl Destructible for Tracker {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Tracker);
        libc::printf(
            c"destroy %d\n".as_ptr() as *const libc::c_char,
            ((*this).tag),
        );
    }
}
pub static mut global_0: std::cell::LazyCell<Tracker> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Tracker = {
            let mut __v: Tracker = ZeroInitialization::zero_init();
            Tracker::constructor_1(&raw mut __v, 1);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut global_0),
            ))
        });
        __static
    }
});
pub unsafe fn exit_from_nested_call_1() {
    libc::printf(
        c"local static %d\n".as_ptr() as *const libc::c_char,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut local_static_2)).tag),
    );
    object!(automatic, Tracker::constructor_1(3));
    libcc2rs::cpp2rust_exit((0));
}
static mut local_static_2: std::cell::LazyCell<Tracker> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Tracker = {
            let mut __v: Tracker = ZeroInitialization::zero_init();
            Tracker::constructor_1(&raw mut __v, 2);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut local_static_2),
            ))
        });
        __static
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    exit_from_nested_call_1();
    libc::printf(c"not reached\n".as_ptr() as *const libc::c_char);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_0);
}
