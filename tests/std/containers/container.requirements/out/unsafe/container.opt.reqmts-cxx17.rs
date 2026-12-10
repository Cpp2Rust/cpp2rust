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
    object!(a, CxxVector<i32>, |a| {
        temporary!(__tmp_1: [ i32 ; 2] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        Constructor::constructor(
            (a),
            (({
                temporary!(
                    __tmp_0 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_1 = [1, 2,]);
                            &mut __tmp_1
                        } as *const i32),
                        2
                    )
                );
                &mut __tmp_0
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<i32>, |b| {
        temporary!(__tmp_3: [ i32 ; 2] );
        temporary!(__tmp_2: CxxInitializerList<i32> );
        Constructor::constructor(
            (b),
            (({
                temporary!(
                    __tmp_2 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_3 = [1, 2,]);
                            &mut __tmp_3
                        } as *const i32),
                        2
                    )
                );
                &mut __tmp_2
            })
            .bind_parameter_object(),),
        )
    });
    object!(c, CxxVector<i32>, |c| {
        temporary!(__tmp_5: [ i32 ; 3] );
        temporary!(__tmp_4: CxxInitializerList<i32> );
        Constructor::constructor(
            (c),
            (({
                temporary!(
                    __tmp_4 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_5 = [1, 2, 3,]);
                            &mut __tmp_5
                        } as *const i32),
                        3
                    )
                );
                &mut __tmp_4
            })
            .bind_parameter_object(),),
        )
    });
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
operators!(
    ordering_Key,
    is_less = |__lhs, __rhs| { ordering_Key::operator_lt(&raw const (*__lhs), __rhs,) },
);
pub unsafe fn test_1() {
    object!(a, CxxVector<ordering_Key>, |a| {
        temporary!(__tmp_7: [ ordering_Key ; 2] );
        temporary!(__tmp_6: CxxInitializerList<ordering_Key> );
        Constructor::constructor(
            (a),
            (({
                temporary!(
                    __tmp_6 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_7 = [ordering_Key { v: 1 }, ordering_Key { v: 2 },]);
                            &mut __tmp_7
                        } as *const ordering_Key),
                        2
                    )
                );
                &mut __tmp_6
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<ordering_Key>, |b| {
        temporary!(__tmp_9: [ ordering_Key ; 2] );
        temporary!(__tmp_8: CxxInitializerList<ordering_Key> );
        Constructor::constructor(
            (b),
            (({
                temporary!(
                    __tmp_8 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_9 = [ordering_Key { v: 1 }, ordering_Key { v: 3 },]);
                            &mut __tmp_9
                        } as *const ordering_Key),
                        2
                    )
                );
                &mut __tmp_8
            })
            .bind_parameter_object(),),
        )
    });
    object!(c, CxxVector<ordering_Key>, |c| {
        temporary!(__tmp_11: [ ordering_Key ; 3] );
        temporary!(__tmp_10: CxxInitializerList<ordering_Key> );
        Constructor::constructor(
            (c),
            (({
                temporary!(
                    __tmp_10 = CxxInitializerList::new(
                        ({
                            temporary!(
                                __tmp_11 = [
                                    ordering_Key { v: 1 },
                                    ordering_Key { v: 2 },
                                    ordering_Key { v: 0 },
                                ]
                            );
                            &mut __tmp_11
                        } as *const ordering_Key),
                        3
                    )
                );
                &mut __tmp_10
            })
            .bind_parameter_object(),),
        )
    });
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
    object!(a, CxxVector<f64>, |a| {
        temporary!(__tmp_13: [ f64 ; 2] );
        temporary!(__tmp_12: CxxInitializerList<f64> );
        Constructor::constructor(
            (a),
            (({
                temporary!(
                    __tmp_12 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_13 = [((f32::NAN) as f64), 1_f64,]);
                            &mut __tmp_13
                        } as *const f64),
                        2
                    )
                );
                &mut __tmp_12
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<f64>, |b| {
        temporary!(__tmp_15: [ f64 ; 2] );
        temporary!(__tmp_14: CxxInitializerList<f64> );
        Constructor::constructor(
            (b),
            (({
                temporary!(
                    __tmp_14 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_15 = [((f32::NAN) as f64), 2_f64,]);
                            &mut __tmp_15
                        } as *const f64),
                        2
                    )
                );
                &mut __tmp_14
            })
            .bind_parameter_object(),),
        )
    });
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
pub unsafe fn __cpp2rust_init_globals() {}
