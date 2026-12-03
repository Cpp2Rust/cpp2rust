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
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct Tracker {
    pub tag: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Tracker {
    unsafe fn constructor(this: *mut Self, (mut tag,): (i32,)) {
        (&raw mut (*this).tag).write(tag);
        (unsafe { libc::printf(c"construct %d\n".as_ptr() as *const libc::c_char, (tag)) });
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Tracker {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Tracker as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Tracker {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Tracker as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl DestructibleUnsafe for Tracker {
    unsafe fn destroy(this: *mut Self) {
        (unsafe {
            libc::printf(
                c"destroy %d\n".as_ptr() as *const libc::c_char,
                ((*this).tag),
            )
        });
    }
}
pub static mut global_0: std::cell::LazyCell<Tracker> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: Tracker = <Tracker>::zero_init();
            <Tracker as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (1,));
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut global_0))
        });
        __static
    }
});
pub unsafe fn exit_from_nested_call_1() {
    (unsafe {
        libc::printf(
            c"local static %d\n".as_ptr() as *const libc::c_char,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut local_static_2)).tag),
        )
    });
    object_unsafe!(automatic, Tracker, (i32,), (3,));
    libcc2rs::cpp2rust_exit(0);
}
static mut local_static_2: std::cell::LazyCell<Tracker> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: Tracker = <Tracker>::zero_init();
            <Tracker as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (2,));
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut local_static_2,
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
    (unsafe { exit_from_nested_call_1() });
    (unsafe { libc::printf(c"not reached\n".as_ptr() as *const libc::c_char) });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_0);
}
