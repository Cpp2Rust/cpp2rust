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
pub static mut moves_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Movable {
    pub x: i32,
    pub y: i32,
}
impl Movable {
    pub unsafe fn constructor_1(self: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*self).x).write(x);
        (&raw mut (*self).y).write(y);
    }
    pub unsafe fn constructor_2(self: *mut Self, other: LvalueRef<Const<Movable>>) {
        let other = (other.as_ptr() as *const Movable);
        (&raw mut (*self).x).write((*other).x);
        (&raw mut (*self).y).write((*other).y);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(self: *mut Self, other: RvalueRef<Movable>) {
        let other = (other.as_ptr() as *mut Movable);
        (&raw mut (*self).x).write((*other).x);
        (&raw mut (*self).y).write((*other).y);
        (*other).x = 0;
        (*other).y = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Holder {
    pub xs: CxxVector<i32>,
    pub ys: CxxVector<i32>,
}
impl Holder {
    pub unsafe fn extract(self: RvalueRef<Self>, __return: *mut Holder) {
        let this = (self.as_ptr() as *mut Holder);
        {
            Constructor::construct(
                (&raw mut (*__return).xs),
                ((&mut (*this).xs).bind_rvalue(),),
            );
            Constructor::construct(
                (&raw mut (*__return).ys),
                ((&mut (*this).ys).bind_rvalue(),),
            );
        };
        return;
    }
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = (_a0.as_ptr() as *mut Holder);
        Constructor::construct((&raw mut (*self).xs), ((&mut (*_a0).xs).bind_rvalue(),));
        Constructor::construct((&raw mut (*self).ys), ((&mut (*_a0).ys).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        Constructor::construct((&raw mut (*self).xs), ());
        Constructor::construct((&raw mut (*self).ys), ());
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, Movable::constructor_1(3, 4));
    object!(__decomp_2, Movable::constructor_3(RvalueRef::bind(&mut m)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    assert!(((__decomp_2.x) == (3)));
    assert!(((__decomp_2.y) == (4)));
    assert!(((m.x) == (0)));
    assert!(((m.y) == (0)));
    object!(h, (Holder), |h| {
        Constructor::construct(
            (&raw mut (*h).xs),
            (
                (&mut (CxxInitializerList::new((&mut ([1, 2, 3]) as *const i32), 3)))
                    .bind_parameter_object(),
            ),
        );
        Constructor::construct(
            (&raw mut (*h).ys),
            (
                (&mut (CxxInitializerList::new((&mut ([4, 5]) as *const i32), 2)))
                    .bind_parameter_object(),
            ),
        );
    });
    object!(__decomp_3, (Holder), |__decomp_3| (&raw mut h)
        .bind_rvalue()
        .extract(__decomp_3,));
    assert!(((CxxVector::size((&mut __decomp_3.xs).bind_lvalue_const())) == (3_usize)));
    assert!(((CxxVector::size((&mut __decomp_3.ys).bind_lvalue_const())) == (2_usize)));
    assert!(((*CxxVector::element((&mut __decomp_3.xs).bind_lvalue(), (2_usize))) == (3)));
    assert!(((*CxxVector::element((&mut __decomp_3.ys).bind_lvalue(), (0_usize))) == (4)));
    assert!((CxxVector::empty((&mut h.xs).bind_lvalue_const())));
    assert!((CxxVector::empty((&mut h.ys).bind_lvalue_const())));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}
