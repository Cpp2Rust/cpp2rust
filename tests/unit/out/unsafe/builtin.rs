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
pub unsafe fn test_expect_0() {
    let mut x: i32 = 42;
    assert!((((((x) == (42)) as i32) as i64) != 0));
}
pub unsafe fn test_ctz_1() {
    assert!((((8_u32).trailing_zeros() as i32) == (3)));
    assert!((((1_u32).trailing_zeros() as i32) == (0)));
}
pub unsafe fn test_clz_2() {
    assert!((((1_u32).leading_zeros() as i32) == (31)));
    assert!((((2147483648_u32).leading_zeros() as i32) == (0)));
}
pub unsafe fn test_bswap16_3() {
    assert!(((((4660 as u16).swap_bytes()) as i32) == (13330)));
}
pub unsafe fn test_bswap32_4() {
    assert!((((305419896_u32).swap_bytes()) == (2018915346_u32)));
}
pub unsafe fn test_bswap64_5() {
    assert!((((81985529216486895_u64).swap_bytes()) == (17279655951921914625_u64)));
}
pub unsafe fn test_ctzl_6() {
    assert!((((8_u64).trailing_zeros() as i32) == (3)));
    assert!((((1_u64).trailing_zeros() as i32) == (0)));
}
pub unsafe fn test_popcountl_7() {
    assert!((((0_u64).count_ones() as i32) == (0)));
    assert!((((255_u64).count_ones() as i32) == (8)));
}
pub unsafe fn test_clzl_8() {
    assert!((((1_u64).leading_zeros() as i32) == (63)));
    assert!((((9223372036854775808_u64).leading_zeros() as i32) == (0)));
}
pub unsafe fn test_inff_9() {
    let mut inf: f32 = f32::INFINITY;
    assert!(((inf) > (0_f32)));
    assert!(((inf) == ((inf) * (2_f32))));
    assert!((((1_f32) / (inf)) == (0_f32)));
}
pub unsafe fn test_nanf_10() {
    let mut nan: f32 = f32::NAN;
    assert!(((nan) != (nan)));
    assert!((!((nan) < (0_f32))));
    assert!((!((nan) > (0_f32))));
}
pub unsafe fn test_mul_overflow_long_11() {
    let mut r: i64 = 0_i64;
    assert!(
        (!({
            let (val, ovf) = (3_i64).overflowing_mul((7_i64));
            *(&mut r as *mut i64) = val;
            ovf
        }))
    );
    assert!(((r) == (21_i64)));
    assert!(
        ({
            let (val, ovf) = (9223372036854775807_i64).overflowing_mul((2_i64));
            *(&mut r as *mut i64) = val;
            ovf
        })
    );
}
pub unsafe fn test_mul_overflow_long_long_12() {
    let mut r: i64 = 0_i64;
    assert!(
        (!({
            let (val, ovf) = (1000_i64).overflowing_mul((1000_i64));
            *(&mut r as *mut i64) = val;
            ovf
        }))
    );
    assert!(((r) == (1000000_i64)));
    assert!(
        ({
            let (val, ovf) = (9223372036854775807_i64).overflowing_mul((2_i64));
            *(&mut r as *mut i64) = val;
            ovf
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
    test_expect_0();
    test_ctz_1();
    test_clz_2();
    test_bswap16_3();
    test_bswap32_4();
    test_bswap64_5();
    test_ctzl_6();
    test_popcountl_7();
    test_clzl_8();
    test_inff_9();
    test_nanf_10();
    test_mul_overflow_long_11();
    test_mul_overflow_long_long_12();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
