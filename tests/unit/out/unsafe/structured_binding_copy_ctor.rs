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
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Counted {
    pub x: i32,
    pub y: i32,
}
impl Counted {
    pub unsafe fn constructor_1(self: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*self).x).write(x);
        (&raw mut (*self).y).write(y);
    }
    pub unsafe fn constructor_2(self: *mut Self, other: LvalueRef<Const<Counted>>) {
        let other = (other.as_ptr() as *const Counted);
        (&raw mut (*self).x).write((((*other).x) * (2)));
        (&raw mut (*self).y).write((((*other).y) * (2)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
pub unsafe fn make_counted_1(__return: *mut Counted) {
    Counted::constructor_1(__return, 5, 6);
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, Counted::constructor_1(1, 2));
    object!(__decomp_2, Counted::constructor_2(LvalueRef::bind(&s)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1)));
    assert!(((__decomp_2.x) == (2)));
    assert!(((__decomp_2.y) == (4)));
    let __decomp_3: *mut Counted = &mut s;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1)));
    assert!((((*__decomp_3).x) == (1)));
    assert!((((*__decomp_3).y) == (2)));
    let __decomp_4: *const Counted = &s;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1)));
    assert!((((*__decomp_4).x) == (1)));
    object!(__decomp_5, (Counted), |__decomp_5| make_counted_1(
        __decomp_5,
    ));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1)));
    assert!(((__decomp_5.x) == (5)));
    assert!(((__decomp_5.y) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
}
