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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
comparisons!(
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct p1_2_reversed_operands_Meters {
    pub value: i32,
}
impl p1_2_reversed_operands_Meters {
    pub unsafe fn operator_eq(this: *const Self, other: *const i32) -> bool {
        return (((*this).value) == (*other));
    }
}
comparisons!(
    p1_2_reversed_operands_Meters,
    i32,
    is_equal =
        |__lhs, __rhs| { p1_2_reversed_operands_Meters::operator_eq(&raw const (*__lhs), __rhs,) },
    is_not_equal = |__lhs, __rhs| {
        !(p1_2_reversed_operands_Meters::operator_eq(&raw const (*__lhs), __rhs))
    },
);
comparisons!(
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct p1_different_types_Meters {
    pub value: i32,
}
impl p1_different_types_Meters {
    pub unsafe fn operator_eq(this: *const Self, other: *const i32) -> bool {
        return (((*this).value) == (*other));
    }
}
comparisons!(
    p1_different_types_Meters,
    i32,
    is_equal =
        |__lhs, __rhs| { p1_different_types_Meters::operator_eq(&raw const (*__lhs), __rhs,) },
    is_not_equal =
        |__lhs, __rhs| { !(p1_different_types_Meters::operator_eq(&raw const (*__lhs), __rhs,)) },
);
comparisons!(
    i32,
    p1_different_types_Meters,
    is_equal =
        |__lhs, __rhs| { p1_different_types_Meters::operator_eq(&raw const (*__rhs), __lhs,) },
    is_not_equal =
        |__lhs, __rhs| { !(p1_different_types_Meters::operator_eq(&raw const (*__rhs), __lhs,)) },
);
pub unsafe fn test_3() {
    let mut lengths: UnsafeCxxVector<
        p1_different_types_Meters,
        UnsafeCxxStdAllocator<p1_different_types_Meters>,
    > = {
        let mut __v: UnsafeCxxVector<
            p1_different_types_Meters,
            UnsafeCxxStdAllocator<p1_different_types_Meters>,
        > = ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([
                    p1_different_types_Meters { value: 1 },
                    p1_different_types_Meters { value: 2 },
                    p1_different_types_Meters { value: 3 },
                ]))
                .bind()
                .as_const_ptr()
                .cast_mut(),
            ),),
        );
        __v
    };
    let mut found: UnsafeRandomAccessIterator<p1_different_types_Meters> = {
        let mut __tmp_4 = {
            UnsafeCxxVector::begin(
                (&mut lengths
                    as LvalueRef<
                        UnsafeCxxVector<
                            p1_different_types_Meters,
                            UnsafeCxxStdAllocator<p1_different_types_Meters>,
                        >,
                    >)
                    .bind(),
            )
        };
        let mut __tmp_5 = {
            UnsafeCxxVector::end(
                (&mut lengths
                    as LvalueRef<
                        UnsafeCxxVector<
                            p1_different_types_Meters,
                            UnsafeCxxStdAllocator<p1_different_types_Meters>,
                        >,
                    >)
                    .bind(),
            )
        };
        let mut __it = (__tmp_4).clone();
        while <UnsafeRandomAccessIterator<p1_different_types_Meters >  as NotEqualComparable>::is_not_equal((&__it).bind(), (&__tmp_5 ).bind()) && !<p1_different_types_Meters  as Cpp17EqualityComparable<i32 >>::is_equal(__it.iter_deref().bind(), (&2 ).bind()) { __it.iter_inc(); }
        __it
    };
    assert!(NotEqualComparable::is_not_equal(
        (&mut found).bind(),
        (&mut {
            UnsafeCxxVector::end(
                (&mut lengths
                    as LvalueRef<
                        UnsafeCxxVector<
                            p1_different_types_Meters,
                            UnsafeCxxStdAllocator<p1_different_types_Meters>,
                        >,
                    >)
                    .bind(),
            )
        })
            .bind()
    ));
    assert!((((*found.iter_deref()).value) == (2)));
    assert!(Cpp17EqualityComparable::is_equal((&mut { { let mut __tmp_7 = { UnsafeCxxVector::begin(((& mut lengths  as LvalueRef<UnsafeCxxVector<p1_different_types_Meters , UnsafeCxxStdAllocator<p1_different_types_Meters > >>)).bind())  };let mut __tmp_8 = { UnsafeCxxVector::end(((& mut lengths  as LvalueRef<UnsafeCxxVector<p1_different_types_Meters , UnsafeCxxStdAllocator<p1_different_types_Meters > >>)).bind())  }; let mut __it = (__tmp_7 ).clone(); while <UnsafeRandomAccessIterator<p1_different_types_Meters >  as NotEqualComparable>::is_not_equal((&__it).bind(), (&__tmp_8 ).bind()) && !<p1_different_types_Meters  as Cpp17EqualityComparable<i32 >>::is_equal(__it.iter_deref().bind(), (&7 ).bind()) { __it.iter_inc(); } __it }  }).bind(), (&mut { UnsafeCxxVector::end(((& mut lengths  as LvalueRef<UnsafeCxxVector<p1_different_types_Meters , UnsafeCxxStdAllocator<p1_different_types_Meters > >>)).bind())  }).bind()) );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct p1_not_equal_only_Code {
    pub value: i32,
}
impl p1_not_equal_only_Code {
    pub unsafe fn operator_ne(this: *const Self, other: *const p1_not_equal_only_Code) -> bool {
        return (((*this).value) != ((*other).value));
    }
}
comparisons!(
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
