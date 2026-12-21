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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct S {
    pub v: CxxVector<i32>,
    pub n: [i32; 2],
}
impl S {
    pub unsafe fn constructor_1(self: *mut Self, mut x: i32) {
        Constructor::construct(
            (&raw mut (*self).v),
            ((x as usize), (&mut x).bind_lvalue_const()),
        );
        (&raw mut (*self).n).write([x, ((x) + (1))]);
    }
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<S>) {
        let _a0 = (_a0.as_ptr() as *mut S);
        Constructor::construct((&raw mut (*self).v), ((&mut (*_a0).v).bind_rvalue(),));
        (&raw mut (*self).n).write(std::array::from_fn::<_, 2, _>(|__i: usize| (*_a0).n[(__i)]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct T {
    pub v: CxxVector<i32>,
}
impl T {
    pub unsafe fn size(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const T);
        return ((CxxVector::size((&(*this).v).bind_lvalue_const())) as i32);
    }
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<T>) {
        let _a0 = (_a0.as_ptr() as *mut T);
        Constructor::construct((&raw mut (*self).v), ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        Constructor::construct((&raw mut (*self).v), ());
    }
}
pub unsafe fn sum_0(s: LvalueRef<Const<S>>) -> i32 {
    let s = (s.as_ptr() as *const S);
    return ((((CxxVector::size((&(*s).v).bind_lvalue_const())) as i32) + ((*s).n[(0) as usize]))
        + ((*s).n[(1) as usize]));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, S::constructor_1(2));
    assert!(((sum_0(LvalueRef::bind(&s),)) == (7)));
    assert!(((shuffle_1(3,)) == (10)));
    object!(t, (T), |t| {
        Constructor::construct(
            (&raw mut (*t).v),
            (
                (&mut (CxxInitializerList::new((&mut ([1, 2]) as *const i32), 2)))
                    .bind_parameter_object(),
            ),
        );
    });
    assert!((((&raw const t).bind_lvalue_const().size()) == (2)));
    return 0;
}
pub unsafe fn shuffle_1(mut x: i32) -> i32 {
    object!(a, S::constructor_1(x));
    object!(b, S::constructor_3(RvalueRef::bind(&mut a)));
    assert!((CxxVector::empty((&mut a.v).bind_lvalue_const())));
    object!(c, S::constructor_1(1));
    assign!(c = RvalueRef(b));
    assert!((CxxVector::empty((&mut b.v).bind_lvalue_const())));
    object!(t, (T), |t| {
        Constructor::construct(
            (&raw mut (*t).v),
            (
                (&mut (CxxInitializerList::new((&mut ([1]) as *const i32), 1)))
                    .bind_parameter_object(),
            ),
        );
    });
    object!(u, T::constructor_3(RvalueRef::bind(&mut t)));
    object!(w, T::constructor_1());
    assign!(w = RvalueRef(u));
    assert!(
        (((((&raw const t).bind_lvalue_const().size()) == (0))
            && (((&raw const u).bind_lvalue_const().size()) == (0)))
            && (((&raw const w).bind_lvalue_const().size()) == (1)))
    );
    return sum_0(LvalueRef::bind(&c));
}
pub unsafe fn __cpp2rust_init_globals() {}
