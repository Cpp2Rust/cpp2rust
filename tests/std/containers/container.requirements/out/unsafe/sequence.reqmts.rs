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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
#[conversion_function(to_i32, LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio >>, i32 )]
pub struct p38_insert_range_by_conversion_function_Ratio {
    pub num: i32,
}
impl p38_insert_range_by_conversion_function_Ratio {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).num;
    }
}
comparisons!(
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
    let mut longs: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> = {
        let mut __v: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    ({
        let ___position: UnsafeRandomAccessIterator<i64> =
            <UnsafeRandomAccessIterator<i64>>::from(UnsafeCxxVector::end(
                (&mut longs as LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>).bind(),
            ));
        let ___first: *mut p38_insert_range_by_conversion_function_Ratio = ratios.as_mut_ptr();
        let ___last: *mut p38_insert_range_by_conversion_function_Ratio =
            ratios.as_mut_ptr().offset((2) as isize);
        longs.insert_66_struct_p38_insert_range_by_conversion_function_Ratio_ptr_void(
            ___position,
            ___first,
            ___last,
        )
    });
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut longs as LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>).bind(),
            0_usize
        )) == (1_i64))
            && ((*UnsafeCxxVector::element(
                (&mut longs as LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>).bind(),
                1_usize
            )) == (2_i64))
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
#[conversion_function(to_i16, LvalueRef<Const<p38_insert_range_best_conversion_function_Level >>, i16 )]
#[conversion_function(to_i64, LvalueRef<Const<p38_insert_range_best_conversion_function_Level >>, i64 )]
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
    let mut ints: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    ({
        let ___position: UnsafeRandomAccessIterator<i32> =
            <UnsafeRandomAccessIterator<i32>>::from(UnsafeCxxVector::end(
                (&mut ints as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ));
        let ___first: *mut p38_insert_range_best_conversion_function_Level = levels.as_mut_ptr();
        let ___last: *mut p38_insert_range_best_conversion_function_Level =
            levels.as_mut_ptr().offset((2) as isize);
        ints.insert_66_struct_p38_insert_range_best_conversion_function_Level_ptr_void(
            ___position,
            ___first,
            ___last,
        )
    });
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut ints as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (3))
            && ((*UnsafeCxxVector::element(
                (&mut ints as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                1_usize
            )) == (4))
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
