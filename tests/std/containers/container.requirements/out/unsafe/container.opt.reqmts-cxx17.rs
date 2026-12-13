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
    object!(a, (CxxVector<i32>), |a| Constructor::constructor(
        (a),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::constructor(
        (b),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    object!(c, (CxxVector<i32>), |c| Constructor::constructor(
        (c),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )) && (!(NotEqualComparable::is_not_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))
    );
    assert!(
        (NotEqualComparable::is_not_equal(
            (&mut a).bind_lvalue_const(),
            (&mut c).bind_lvalue_const()
        )) && (!(Cpp17EqualityComparable::is_equal(
            (&mut a).bind_lvalue_const(),
            (&mut c).bind_lvalue_const()
        )))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ordering_Key {
    pub v: i32,
}
impl ordering_Key {
    pub unsafe fn operator_lt(this: *const Self, o: *const ordering_Key) -> bool {
        return (((*this).v) < ((*o).v));
    }
}
pub unsafe fn test_1() {
    object!(a, (CxxVector<ordering_Key>), |a| Constructor::constructor(
        (a),
        ((&mut (CxxInitializerList::new(
            (&mut ([ordering_Key { v: 1 }, ordering_Key { v: 2 },]) as *const ordering_Key),
            2
        )))
            .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<ordering_Key>), |b| Constructor::constructor(
        (b),
        ((&mut (CxxInitializerList::new(
            (&mut ([ordering_Key { v: 1 }, ordering_Key { v: 3 },]) as *const ordering_Key),
            2
        )))
            .bind_parameter_object(),)
    ));
    object!(c, (CxxVector<ordering_Key>), |c| Constructor::constructor(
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
        ((LessThanComparable::is_less((&mut a).bind_lvalue_const(), (&mut b).bind_lvalue_const()))
            && (!(LessThanComparable::is_less(
                (&mut b).bind_lvalue_const(),
                (&mut a).bind_lvalue_const()
            ))))
            && (LessThanComparable::is_less(
                (&mut a).bind_lvalue_const(),
                (&mut c).bind_lvalue_const()
            ))
    );
    assert!(
        (GreaterThanComparable::is_greater(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )) && (!(GreaterThanComparable::is_greater(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))
    );
    assert!(
        ((LessEqualComparable::is_less_equal(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )) && (LessEqualComparable::is_less_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))) && (!(LessEqualComparable::is_less_equal(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))
    );
    assert!(
        ((GreaterEqualComparable::is_greater_equal(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )) && (GreaterEqualComparable::is_greater_equal(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        ))) && (!(GreaterEqualComparable::is_greater_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))
    );
}
pub unsafe fn test_2() {
    object!(a, (CxxVector<f64>), |a| Constructor::constructor(
        (a),
        (
            (&mut (CxxInitializerList::new(
                (&mut ([((f32::NAN) as f64), 1_f64,]) as *const f64),
                2
            )))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<f64>), |b| Constructor::constructor(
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
        (((LessThanComparable::is_less(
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
        )))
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
impl
    LessThanComparable<ordering_Key, LvalueRef<Const<ordering_Key>>, LvalueRef<Const<ordering_Key>>>
    for ordering_Key
{
    type Result = bool;
    unsafe fn less(
        __return: *mut bool,
        a: LvalueRef<Const<ordering_Key>>,
        b: LvalueRef<Const<ordering_Key>>,
    ) {
        let a = (a.as_ptr() as *const ordering_Key);
        let b = (b.as_ptr() as *const ordering_Key);
        __return.write(ordering_Key::operator_lt(&raw const (*a), b));
    }
    unsafe fn is_less(
        a: LvalueRef<Const<ordering_Key>>,
        b: LvalueRef<Const<ordering_Key>>,
    ) -> bool {
        let a = (a.as_ptr() as *const ordering_Key);
        let b = (b.as_ptr() as *const ordering_Key);
        {
            temporary!(__tmp_0: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_0 = ordering_Key::operator_lt(&raw const (*a), b,));
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_0))
                });
                __v
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
