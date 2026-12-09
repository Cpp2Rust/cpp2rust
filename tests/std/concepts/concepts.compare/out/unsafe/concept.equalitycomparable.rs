#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut not_equal_calls_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_3_not_equal_Meters {
    pub value: i32,
}
impl p1_3_not_equal_Meters {
    pub unsafe fn operator_eq(this: *const Self, other: *const p1_3_not_equal_Meters) -> bool {
        return (((*this).value) == ((*other).value));
    }
    pub unsafe fn operator_ne(this: *const Self, other: *const p1_3_not_equal_Meters) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut not_equal_calls_0)).prefix_inc();
        return (((*this).value) != ((*other).value));
    }
}
operators!(
    p1_3_not_equal_Meters,
    is_equal = |__lhs, __rhs| { p1_3_not_equal_Meters::operator_eq(&raw const (*__lhs), __rhs,) },
    is_not_equal =
        |__lhs, __rhs| { p1_3_not_equal_Meters::operator_ne(&raw const (*__lhs), __rhs,) },
);
pub unsafe fn test_1() {
    let mut three: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 3 };
    let mut also_three: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 3 };
    let mut four: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 4 };
    assert!(p1_3_not_equal_Meters::operator_eq(
        &raw const three,
        &also_three,
    ));
    assert!(!(p1_3_not_equal_Meters::operator_ne(&raw const three, &also_three,)));
    assert!(p1_3_not_equal_Meters::operator_ne(&raw const three, &four,));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut not_equal_calls_0)) == (2)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_2_reversed_operands_Meters {
    pub value: i32,
}
impl p1_2_reversed_operands_Meters {
    pub unsafe fn operator_eq(this: *const Self, other: *const i32) -> bool {
        return (((*this).value) == (*other));
    }
}
operators!(
    p1_2_reversed_operands_Meters,
    i32,
    is_equal =
        |__lhs, __rhs| { p1_2_reversed_operands_Meters::operator_eq(&raw const (*__lhs), __rhs,) },
    is_not_equal = |__lhs, __rhs| {
        !(p1_2_reversed_operands_Meters::operator_eq(&raw const (*__lhs), __rhs))
    },
);
operators!(
    i32,
    p1_2_reversed_operands_Meters,
    is_equal =
        |__lhs, __rhs| { p1_2_reversed_operands_Meters::operator_eq(&raw const (*__rhs), __lhs,) },
    is_not_equal = |__lhs, __rhs| {
        !(p1_2_reversed_operands_Meters::operator_eq(&raw const (*__rhs), __lhs))
    },
);
pub unsafe fn test_2() {
    let mut three: p1_2_reversed_operands_Meters = p1_2_reversed_operands_Meters { value: 3 };
    assert!(p1_2_reversed_operands_Meters::operator_eq(
        &raw const three,
        &mut 3,
    ));
    assert!(p1_2_reversed_operands_Meters::operator_eq(
        &raw const three,
        &mut 3,
    ));
    assert!(!(p1_2_reversed_operands_Meters::operator_eq(&raw const three, &mut 4,)));
    assert!(!(p1_2_reversed_operands_Meters::operator_eq(&raw const three, &mut 4,)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_different_types_Meters {
    pub value: i32,
}
impl p1_different_types_Meters {
    pub unsafe fn operator_eq(this: *const Self, other: *const i32) -> bool {
        return (((*this).value) == (*other));
    }
}
operators!(
    p1_different_types_Meters,
    i32,
    is_equal =
        |__lhs, __rhs| { p1_different_types_Meters::operator_eq(&raw const (*__lhs), __rhs,) },
    is_not_equal =
        |__lhs, __rhs| { !(p1_different_types_Meters::operator_eq(&raw const (*__lhs), __rhs,)) },
);
operators!(
    i32,
    p1_different_types_Meters,
    is_equal =
        |__lhs, __rhs| { p1_different_types_Meters::operator_eq(&raw const (*__rhs), __lhs,) },
    is_not_equal =
        |__lhs, __rhs| { !(p1_different_types_Meters::operator_eq(&raw const (*__rhs), __lhs,)) },
);
pub unsafe fn test_3() {
    object!(lengths, CxxVector<p1_different_types_Meters>, |lengths| {
        let mut __tmp_4: CxxInitializerList<p1_different_types_Meters>;
        Constructor::constructor(
            (lengths),
            (({
                __tmp_4 = CxxInitializerList::new([
                    p1_different_types_Meters { value: 1 },
                    p1_different_types_Meters { value: 2 },
                    p1_different_types_Meters { value: 3 },
                ]);
                &mut __tmp_4
            })
            .bind_parameter_object(),),
        )
    });
    object!(
        found,
        RandomAccessIterator<p1_different_types_Meters>,
        |found| {
            let mut __tmp_5: RandomAccessIterator<p1_different_types_Meters> =
                ZeroInitialization::zero_init();
            let mut __tmp_6: RandomAccessIterator<p1_different_types_Meters> =
                ZeroInitialization::zero_init();
            {
                let __it = ({
                    (&raw mut __tmp_5).write(CxxVector::begin((&mut lengths).bind_lvalue()));
                    &mut __tmp_5
                })
                .bind_parameter_object()
                .as_ptr();
                let __last = ({
                    (&raw mut __tmp_6).write(CxxVector::end((&mut lengths).bind_lvalue()));
                    &mut __tmp_6
                })
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&2).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                MoveConstructible::move_constructor((found), __it.bind_rvalue());
            }
        }
    );
    assert!(NotEqualComparable::is_not_equal(
        (&mut found).bind_lvalue_const(),
        (temporary!(RandomAccessIterator<p1_different_types_Meters>, |__this| {
            (__this).write(CxxVector::end((&mut lengths).bind_lvalue()))
        }))
        .bind_lvalue_const()
    ));
    assert!(
        (((*Indirection::indirection((&mut found).bind_lvalue_const()).as_ptr()).value) == (2))
    );
    {
        let mut __tmp_9: RandomAccessIterator<p1_different_types_Meters> =
            ZeroInitialization::zero_init();
        let mut __tmp_10: RandomAccessIterator<p1_different_types_Meters> =
            ZeroInitialization::zero_init();
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(RandomAccessIterator<p1_different_types_Meters>, |__this| {
                let __it = ({
                    (&raw mut __tmp_9).write(CxxVector::begin((&mut lengths).bind_lvalue()));
                    &mut __tmp_9
                })
                .bind_parameter_object()
                .as_ptr();
                let __last = ({
                    (&raw mut __tmp_10).write(CxxVector::end((&mut lengths).bind_lvalue()));
                    &mut __tmp_10
                })
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&7).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                MoveConstructible::move_constructor((__this), __it.bind_rvalue());
            }))
            .bind_lvalue_const(),
            (temporary!(RandomAccessIterator<p1_different_types_Meters>, |__this| {
                (__this).write(CxxVector::end((&mut lengths).bind_lvalue()))
            }))
            .bind_lvalue_const()
        ))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_not_equal_only_Code {
    pub value: i32,
}
impl p1_not_equal_only_Code {
    pub unsafe fn operator_ne(this: *const Self, other: *const p1_not_equal_only_Code) -> bool {
        return (((*this).value) != ((*other).value));
    }
}
operators!(
    p1_not_equal_only_Code,
    is_not_equal =
        |__lhs, __rhs| { p1_not_equal_only_Code::operator_ne(&raw const (*__lhs), __rhs,) },
);
const _: () = assert!(!(false), "!std::equality_comparable<Code>");
pub unsafe fn test_4() {
    let mut a: p1_not_equal_only_Code = p1_not_equal_only_Code { value: 1 };
    let mut b: p1_not_equal_only_Code = p1_not_equal_only_Code { value: 2 };
    assert!(p1_not_equal_only_Code::operator_ne(&raw const a, &b,));
    assert!(
        !({
            let _other: *const p1_not_equal_only_Code = &a;
            p1_not_equal_only_Code::operator_ne(&raw const a, _other)
        })
    );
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
    test_4();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const not_equal_calls_0);
}
