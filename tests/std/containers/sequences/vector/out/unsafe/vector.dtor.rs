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
pub static mut destroyed_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Counted {
    pub v: i32,
}
impl Destructible for Counted {
    unsafe fn destroy(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut Counted);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)).postfix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Holder {
    pub items: CxxVector<Counted>,
}
impl Holder {
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = (_a0.as_ptr() as *mut Holder);
        Constructor::construct(
            (&raw mut (*self).items),
            ((&mut (*_a0).items).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        Constructor::construct((&raw mut (*self).items), ());
    }
}
pub unsafe fn test_1() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    {
        object!(v, (CxxVector<Counted>), |v| Constructor::construct(
            (v),
            ((3_usize),)
        ));
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (0)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (3)));
}
pub unsafe fn test_2() {
    {
        object!(h, (Holder), |h| {
            Constructor::construct((&raw mut (*h).items), ((2_usize),));
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (2)));
}
pub unsafe fn test_3() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    let mut p: *mut CxxVector<Counted> = {
        let __p: *mut CxxVector<Counted> = Box::leak(Box::new(<CxxVector<Counted>>::zero_init()));
        Constructor::construct((__p), ((4_usize),));
        __p
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (0)));
    Destructible::destroy((p).bind_lvalue());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (4)));
    c_free((p as *mut ::libc::c_void));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_2();
    test_3();
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counted {
    unsafe fn construct(self: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        self.write((*args).clone());
    }
}
impl Constructor<()> for Counted {
    unsafe fn construct(self: *mut Self, __args: ()) {
        let () = __args;
        self.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    unsafe fn construct(self: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        self.write((*args).clone());
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const destroyed_0);
}
