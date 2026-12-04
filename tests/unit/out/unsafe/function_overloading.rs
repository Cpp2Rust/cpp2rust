extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(mut x: i32) -> i32 {
    return x;
}
pub unsafe fn foo_1(mut x: *mut i32) -> i32 {
    return (*x);
}
pub unsafe fn foo_2(mut x: *mut i32, mut y: *mut i32) -> i32 {
    return ((*x) + (*y));
}
pub unsafe fn foo_3(mut x: *mut i32, mut y: *mut i32, z: *mut i32) -> i32 {
    return (((*x) + (*y)) + (*z));
}
pub unsafe fn bar_4(x: *mut i32) -> i32 {
    return (*x);
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Foo {}
impl Foo {
    pub unsafe fn foo_1(this: *const Self) {}
    pub unsafe fn foo_2(this: *mut Self) {}
    pub unsafe fn method_3(this: *mut Self, mut x: i32) {}
    pub unsafe fn method_4(this: *const Self, mut x: i32) {}
    pub unsafe fn method2_5(this: *const Self, mut x: i32, mut y: i32) {}
    pub unsafe fn method2_6(this: *const Self, mut x: f64, mut y: f64) {}
}
pub unsafe fn func_5(mut x: i32) -> i32 {
    return 1;
}
pub unsafe fn func_6(mut x: *mut i32) -> i32 {
    return 1;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 1;
    let mut out: i32 = 0;
    out += (unsafe { foo_0(0) });
    out += (unsafe { foo_1((&mut x as *mut i32)) });
    out += (unsafe { bar_4(&mut x) });
    out += (unsafe {
        let _x: *mut i32 = (&mut x as *mut i32);
        let _y: *mut i32 = (&mut x as *mut i32);
        let _z: *mut i32 = &mut x;
        foo_3(_x, _y, _z)
    });
    out += (unsafe {
        let _x: *mut i32 = (&mut x as *mut i32);
        let _y: *mut i32 = (&mut x as *mut i32);
        foo_2(_x, _y)
    });
    let mut bar: i32 = 5;
    out += (((bar) + (unsafe { foo_0(0) })) + (unsafe { foo_1((&mut x as *mut i32)) }));
    let mut foo1: Foo = unsafe { <Foo>::zero_init() };
    let foo2: Foo = unsafe { <Foo>::zero_init() };
    (unsafe { Foo::foo_2(&raw mut foo1) });
    (unsafe { Foo::method_3(&raw mut foo1, 1) });
    (unsafe { Foo::foo_1(&raw const foo2) });
    (unsafe { Foo::method_4(&raw const foo2, 2) });
    assert!(((out) == (13)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
