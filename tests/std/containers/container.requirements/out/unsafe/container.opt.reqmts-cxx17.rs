#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    object!(c, (CxxVector<i32>), |c| Constructor::construct(
        (c),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    assert!(
        ((Cpp17EqualityComparable::is_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )) && (!(NotEqualComparable::is_not_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))))
    );
    assert!(
        ((NotEqualComparable::is_not_equal(
            (&mut a).bind_lvalue_const(),
            (&mut c).bind_lvalue_const()
        )) && (!(Cpp17EqualityComparable::is_equal(
            (&mut a).bind_lvalue_const(),
            (&mut c).bind_lvalue_const()
        ))))
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ordering_Key {
    pub v: i32,
}
impl ordering_Key {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<ordering_Key>>,
    ) -> bool {
        let this = (this.as_ptr() as *const ordering_Key);
        let o = (o.as_ptr() as *const ordering_Key);
        return (((*this).v) < ((*o).v));
    }
}
pub unsafe fn test_1() {
    object!(a, (CxxVector<ordering_Key>), |a| Constructor::construct(
        (a),
        ((&mut (CxxInitializerList::new(
            (&mut ([ordering_Key { v: 1 }, ordering_Key { v: 2 },]) as *const ordering_Key),
            2
        )))
            .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<ordering_Key>), |b| Constructor::construct(
        (b),
        ((&mut (CxxInitializerList::new(
            (&mut ([ordering_Key { v: 1 }, ordering_Key { v: 3 },]) as *const ordering_Key),
            2
        )))
            .bind_parameter_object(),)
    ));
    object!(c, (CxxVector<ordering_Key>), |c| Constructor::construct(
        (c),
        ((&mut (CxxInitializerList::new(
            (&mut ([
                ordering_Key { v: 1 },
                ordering_Key { v: 2 },
                ordering_Key { v: 0 },
            ]) as *const ordering_Key),
            3
        )))
            .bind_parameter_object(),)
    ));
    assert!(
        (((LessThanComparable::is_less(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )) && (!(LessThanComparable::is_less(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))) && (LessThanComparable::is_less(
            (&mut a).bind_lvalue_const(),
            (&mut c).bind_lvalue_const()
        )))
    );
    assert!(
        ((GreaterThanComparable::is_greater(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )) && (!(GreaterThanComparable::is_greater(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))))
    );
    assert!(
        (((LessEqualComparable::is_less_equal(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )) && (LessEqualComparable::is_less_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))) && (!(LessEqualComparable::is_less_equal(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        ))))
    );
    assert!(
        (((GreaterEqualComparable::is_greater_equal(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )) && (GreaterEqualComparable::is_greater_equal(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        ))) && (!(GreaterEqualComparable::is_greater_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))))
    );
}
pub unsafe fn test_2() {
    object!(a, (CxxVector<f64>), |a| Constructor::construct(
        (a),
        (
            (&mut (CxxInitializerList::new(
                (&mut ([((f32::NAN) as f64), 1_f64,]) as *const f64),
                2
            )))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<f64>), |b| Constructor::construct(
        (b),
        (
            (&mut (CxxInitializerList::new(
                (&mut ([((f32::NAN) as f64), 2_f64,]) as *const f64),
                2
            )))
                .bind_parameter_object(),
        )
    ));
    assert!(
        ((((LessThanComparable::is_less(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )) && (GreaterThanComparable::is_greater(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        ))) && (LessEqualComparable::is_less_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))) && (!(GreaterEqualComparable::is_greater_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_2();
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for ordering_Key {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl IsNothrowMoveConstructible for ordering_Key {
    type Type = TrueType;
}
impl IsCopyConstructible for ordering_Key {
    type Type = TrueType;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for ordering_Key {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for ordering_Key {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
