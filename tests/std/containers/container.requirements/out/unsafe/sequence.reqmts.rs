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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p38_insert_range_by_conversion_function_Ratio {
    pub num: i32,
}
impl p38_insert_range_by_conversion_function_Ratio {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).num;
    }
}
operators!(
    p38_insert_range_by_conversion_function_Ratio,
    is_equal = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs)))
            == (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))))
    },
    is_not_equal = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs)))
            != (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))))
    },
    is_less = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs)))
            < (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))))
    },
    is_greater = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs)))
            > (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))))
    },
    is_less_equal = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs)))
            <= (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))))
    },
    is_greater_equal = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs)))
            >= (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))))
    },
);
pub unsafe fn test_0() {
    let mut ratios: [p38_insert_range_by_conversion_function_Ratio; 2] = [
        p38_insert_range_by_conversion_function_Ratio { num: 1 },
        p38_insert_range_by_conversion_function_Ratio { num: 2 },
    ];
    object!(longs, CxxVector<i64>, |longs| {
        DefaultConstructible::default_constructor((longs))
    });
    {
        temporary!(__tmp_0: RandomAccessIterator<i64> );
        CxxVector::insert_iterators(
            (&mut longs).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        temporary!(__tmp_0 = CxxVector::end((&mut longs).bind_lvalue()));
                        &mut __tmp_0
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            ratios.as_mut_ptr(),
            ratios.as_mut_ptr().offset((2) as isize),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                __return.write(
                    (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__arg0))
                        as i64),
                );
            },
        )
    };
    assert!(
        ((*CxxVector::element((&mut longs).bind_lvalue(), 0_usize)) == (1_i64))
            && ((*CxxVector::element((&mut longs).bind_lvalue(), 1_usize)) == (2_i64))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p38_insert_range_best_conversion_function_Level {
    pub raw_: i32,
}
impl p38_insert_range_best_conversion_function_Level {
    pub unsafe fn to_i16(this: *const Self) -> i16 {
        return ((*this).raw_ as i16);
    }
    pub unsafe fn to_i64(this: *const Self) -> i64 {
        return (((*this).raw_ as i64) * (100_i64));
    }
}
pub unsafe fn test_1() {
    let mut levels: [p38_insert_range_best_conversion_function_Level; 2] = [
        p38_insert_range_best_conversion_function_Level { raw_: 3 },
        p38_insert_range_best_conversion_function_Level { raw_: 4 },
    ];
    object!(ints, CxxVector<i32>, |ints| {
        DefaultConstructible::default_constructor((ints))
    });
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> );
        CxxVector::insert_iterators(
            (&mut ints).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        temporary!(__tmp_1 = CxxVector::end((&mut ints).bind_lvalue()));
                        &mut __tmp_1
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            levels.as_mut_ptr(),
            levels.as_mut_ptr().offset((2) as isize),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                __return.write(
                    (p38_insert_range_best_conversion_function_Level::to_i16(&raw const (*__arg0))
                        as i32),
                );
            },
        )
    };
    assert!(
        ((*CxxVector::element((&mut ints).bind_lvalue(), 0_usize)) == (3))
            && ((*CxxVector::element((&mut ints).bind_lvalue(), 1_usize)) == (4))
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
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
