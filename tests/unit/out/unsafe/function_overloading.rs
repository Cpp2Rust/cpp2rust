#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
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
pub unsafe fn foo_3(mut x: *mut i32, mut y: *mut i32, z: LvalueRef<i32>) -> i32 {
    let z = (z.as_ptr() as *mut i32);
    return (((*x) + (*y)) + (*z));
}
pub unsafe fn bar_4(x: LvalueRef<i32>) -> i32 {
    let x = (x.as_ptr() as *mut i32);
    return (*x);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Foo {}
impl Foo {
    pub unsafe fn foo_1(self: LvalueRef<Const<Self>>) {
        let this = (self.as_ptr() as *const Foo);
    }
    pub unsafe fn foo_2(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut Foo);
    }
    pub unsafe fn method_3(self: LvalueRef<Self>, mut x: i32) {
        let this = (self.as_ptr() as *mut Foo);
    }
    pub unsafe fn method_4(self: LvalueRef<Const<Self>>, mut x: i32) {
        let this = (self.as_ptr() as *const Foo);
    }
    pub unsafe fn method2_5(self: LvalueRef<Const<Self>>, mut x: i32, mut y: i32) {
        let this = (self.as_ptr() as *const Foo);
    }
    pub unsafe fn method2_6(self: LvalueRef<Const<Self>>, mut x: f64, mut y: f64) {
        let this = (self.as_ptr() as *const Foo);
    }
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
    out += foo_0(0);
    out += foo_1((&mut x as *mut i32));
    out += bar_4(LvalueRef::bind(&mut x));
    out += ({
        let _x: *mut i32 = (&mut x as *mut i32);
        let _y: *mut i32 = (&mut x as *mut i32);
        let _z: *mut i32 = &mut x;
        foo_3(_x, _y, LvalueRef::bind(_z))
    });
    out += ({
        let _x: *mut i32 = (&mut x as *mut i32);
        let _y: *mut i32 = (&mut x as *mut i32);
        foo_2(_x, _y)
    });
    let mut bar: i32 = 5;
    out += (((bar) + (foo_0(0))) + (foo_1((&mut x as *mut i32))));
    let mut foo1: Foo = <Foo>::default();
    let foo2: Foo = <Foo>::default();
    (&raw mut foo1).bind_lvalue().foo_2();
    (&raw mut foo1).bind_lvalue().method_3(1);
    (&raw const foo2).bind_lvalue_const().foo_1();
    (&raw const foo2).bind_lvalue_const().method_4(2);
    assert!(((out) == (13)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
