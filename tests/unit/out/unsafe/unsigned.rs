#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: u32 = (-1_i32 as u32);
    assert!(
        ((x) == ({
            let mut __v: u32 = ZeroInitialization::zero_init();
            (&raw mut __v).write(NumericLimits::max());
            __v
        }))
    );
    let mut v1: i32 = (((x) & (1_u32)) as i32);
    let mut v2: u32 = ((x) & (1_u32));
    let mut p: *mut u32 = (&mut x as *mut u32);
    let mut b: bool = (((*p) & (255_u32)) != 0);
    let mut a: i32 = (((*p) & (255_u32)) as i32);
    assert!(((a) == (255)));
    assert!(((((0_u32).bit_width() as i32) == (0)) && (((x).bit_width() as i32) == (32))));
    assert!(
        ((({
            let mut __v: u32 = ZeroInitialization::zero_init();
            (&raw mut __v).write((0_u32).isolate_highest_one());
            __v
        }) == (0_u32))
            && (({
                let mut __v: u32 = ZeroInitialization::zero_init();
                (&raw mut __v).write((100_u32).isolate_highest_one());
                __v
            }) == (64_u32)))
    );
    assert!(
        ((({
            let mut __v: u32 = ZeroInitialization::zero_init();
            (&raw mut __v).write((0_u32).next_power_of_two());
            __v
        }) == (1_u32))
            && (({
                let mut __v: u32 = ZeroInitialization::zero_init();
                (&raw mut __v).write((100_u32).next_power_of_two());
                __v
            }) == (128_u32)))
    );
    assert!((((64_u32).is_power_of_two()) && (!((0_u32).is_power_of_two()))));
    let mut byte: u8 = 129_u8;
    assert!(
        (((({
            let mut __v: u8 = ZeroInitialization::zero_init();
            (&raw mut __v).write((byte).rotate_left((1) as u32));
            __v
        }) as i32)
            == (3))
            && ((({
                let mut __v: u8 = ZeroInitialization::zero_init();
                (&raw mut __v).write((byte).rotate_left((-1_i32) as u32));
                __v
            }) as i32)
                == (192)))
    );
    assert!(
        (((({
            let mut __v: u8 = ZeroInitialization::zero_init();
            (&raw mut __v).write((byte).rotate_right((1) as u32));
            __v
        }) as i32)
            == (192))
            && ((({
                let mut __v: u8 = ZeroInitialization::zero_init();
                (&raw mut __v).write((byte).rotate_right((9) as u32));
                __v
            }) as i32)
                == (192)))
    );
    assert!(((((1_u8).leading_zeros() as i32) == (7)) && (((byte).leading_ones() as i32) == (1))));
    let mut wide: u64 = 240_u64;
    assert!(
        ((((wide).trailing_zeros() as i32) == (4))
            && ((((wide) >> (4)).trailing_ones() as i32) == (4)))
    );
    assert!(((((wide).count_ones() as i32) == (4)) && (((0_u64).leading_zeros() as i32) == (64))));
    object!(floor_byte, (u8), |floor_byte| (floor_byte)
        .write((byte).isolate_highest_one()));
    object!(ceil_wide, (u64), |ceil_wide| (ceil_wide)
        .write(((wide).wrapping_add(1_u64)).next_power_of_two()));
    object!(rot_wide, (u64), |rot_wide| (rot_wide)
        .write((wide).rotate_left((60) as u32)));
    assert!(
        ((((floor_byte as i32) == (128)) && ((ceil_wide) == (256_u64)))
            && ((rot_wide) == (15_u64)))
    );
    let mut ul: u64 = (((1_u64) << (40)) | (1_u64));
    assert!(((((ul).count_ones() as i32) == (2)) && (((ul).leading_zeros() as i32) == (23))));
    assert!(
        ((((ul).bit_width() as i32) == (41))
            && (({
                let mut __v: u64 = ZeroInitialization::zero_init();
                (&raw mut __v).write((ul).isolate_highest_one());
                __v
            }) == ((1_u64) << (40))))
    );
    assert!(
        (({
            let mut __v: u64 = ZeroInitialization::zero_init();
            (&raw mut __v).write((ul).rotate_right((1) as u32));
            __v
        }) == (((1_u64) << (39)) | ((1_u64) << (63))))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
