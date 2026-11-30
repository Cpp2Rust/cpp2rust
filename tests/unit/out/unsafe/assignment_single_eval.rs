extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut rows_0: std::cell::LazyCell<[[u32; 2]; 2]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u32, 10_u32], [20_u32, 30_u32]] });
pub static mut global_1: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 10_u32 });
pub unsafe fn mutate_global_2() -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_1)) = 20_u32;
    return 5_u32;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Holder {
    pub value: u32,
}
pub static mut holder_3: std::cell::LazyCell<Holder> =
    std::cell::LazyCell::new(|| unsafe { Holder { value: 10_u32 } });
pub unsafe fn inspect_4(mut value: u32) -> u32 {
    return (value).wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut holder_3)).value);
}
pub unsafe fn test_5() {
    let mut a: [u32; 4] = [10_u32, 20_u32, 30_u32, 40_u32];
    let mut i: i32 = 0;
    match ({ 5_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = (((*__tmp_1) as u32).wrapping_add((__tmp_0 as u32))) as u32;
        }
    };
    let mut compound: u32 = (match ({ 5_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_2, __tmp_3) => {
            (*__tmp_3) = (((*__tmp_3) as u32).wrapping_add((__tmp_2 as u32))) as u32;
            (*__tmp_3).clone()
        }
    });
    let mut assigned: u32 = (match ({ 99_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_4, __tmp_5) => {
            (*__tmp_5) = __tmp_4;
            (*__tmp_5).clone()
        }
    });
    let mut local: u32 = 10_u32;
    let mut scalar: u32 = ({
        local = (local).wrapping_add(5_u32);
        local
    });
    let mut element: u32 = ({
        a[(0) as usize] = (a[(0) as usize]).wrapping_add(5_u32);
        a[(0) as usize]
    });
    (unsafe {
        libc::printf(
            c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
            (local as i32),
            (scalar as i32),
            (element as i32),
            (a[(0) as usize] as i32),
        )
    });
    (unsafe {
        libc::printf(
            c"%d %d %d: %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (compound as i32),
            (assigned as i32),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
            (a[(2) as usize] as i32),
            (a[(3) as usize] as i32),
        )
    });
}
pub unsafe fn test_6() {
    let mut a: [i16; 4] = [10_i16, 20_i16, 30_i16, 40_i16];
    let mut i: i32 = 0;
    match ({ 5 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_6, __tmp_7) => {
            (*__tmp_7) = (((*__tmp_7) as i32) + (__tmp_6 as i32)) as i16;
        }
    };
    let mut compound: i16 = (match ({ 5 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_8, __tmp_9) => {
            (*__tmp_9) = (((*__tmp_9) as i32) + (__tmp_8 as i32)) as i16;
            (*__tmp_9).clone()
        }
    });
    let mut assigned: i16 = (match ({ 99_i16 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_10, __tmp_11) => {
            (*__tmp_11) = __tmp_10;
            (*__tmp_11).clone()
        }
    });
    let mut local: i16 = 10_i16;
    let mut scalar: i16 = ({
        local = ((local as i32) + 5) as i16;
        local
    });
    let mut element: i16 = ({
        a[(0) as usize] = ((a[(0) as usize] as i32) + 5) as i16;
        a[(0) as usize]
    });
    (unsafe {
        libc::printf(
            c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
            (local as i32),
            (scalar as i32),
            (element as i32),
            (a[(0) as usize] as i32),
        )
    });
    (unsafe {
        libc::printf(
            c"%d %d %d: %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (compound as i32),
            (assigned as i32),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
            (a[(2) as usize] as i32),
            (a[(3) as usize] as i32),
        )
    });
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_5() });
    (unsafe { test_6() });
    let mut row: i32 = 0;
    let mut nested: u32 = (match (
        { 1_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut rows_0))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut rows_0))
                [(row.postfix_inc()) as usize][(0) as usize]) as usize][(0) as usize]),
    ) {
        (__tmp_12, __tmp_13) => {
            (*__tmp_13) = (((*__tmp_13) as u32).wrapping_add((__tmp_12 as u32))) as u32;
            (*__tmp_13).clone()
        }
    });
    let mut global_result: u32 = (match (
        { (unsafe { mutate_global_2() }) },
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_1)),
    ) {
        (__tmp_14, __tmp_15) => {
            (*__tmp_15) = (((*__tmp_15) as u32).wrapping_add((__tmp_14 as u32))) as u32;
            (*__tmp_15).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"%u %u\n".as_ptr() as *const libc::c_char,
            (global_result),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_1)),
        )
    });
    (unsafe {
        libc::printf(
            c"%u\n".as_ptr() as *const libc::c_char,
            (unsafe {
                inspect_4(
                    match (
                        { (unsafe { mutate_global_2() }) },
                        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut holder_3)).value),
                    ) {
                        (__tmp_16, __tmp_17) => {
                            (*__tmp_17) =
                                (((*__tmp_17) as u32).wrapping_add((__tmp_16 as u32))) as u32;
                            (*__tmp_17).clone()
                        }
                    },
                )
            }),
        )
    });
    (unsafe {
        libc::printf(
            c"%d %u %u\n".as_ptr() as *const libc::c_char,
            (row),
            (nested),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut rows_0))[(0) as usize][(0) as usize]),
        )
    });
    let mut index: u32 = 0_u32;
    let mut other: u32 = 77_u32;
    let mut slots: [Slot_7; 2] = [Slot_7 { value: &mut index }, Slot_7 { value: &mut other }];
    let mut member: u32 = (match ({ 1_u32 }, &mut (*slots[(index) as usize].value)) {
        (__tmp_18, __tmp_19) => {
            (*__tmp_19) = (((*__tmp_19) as u32).wrapping_add((__tmp_18 as u32))) as u32;
            (*__tmp_19).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"%u %u %u\n".as_ptr() as *const libc::c_char,
            (index),
            (other),
            (member),
        )
    });
    index = 0_u32;
    member = (match ({ 1_u32 }, &mut (*slots[(index) as usize].value)) {
        (__tmp_20, __tmp_21) => {
            (*__tmp_21) = __tmp_20;
            (*__tmp_21).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"%u %u %u\n".as_ptr() as *const libc::c_char,
            (index),
            (other),
            (member),
        )
    });
    let mut first: Index_8 = Index_8 { value: 0_u32 };
    let mut second: Index_8 = Index_8 { value: 77_u32 };
    let mut groups: [Group_9; 2] = [Group_9 { ref_: &mut first }, Group_9 { ref_: &mut second }];
    member = (match (
        { 1_u32 },
        &mut ((*groups[(first.value) as usize].ref_).value),
    ) {
        (__tmp_22, __tmp_23) => {
            (*__tmp_23) = (((*__tmp_23) as u32).wrapping_add((__tmp_22 as u32))) as u32;
            (*__tmp_23).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"%u %u %u\n".as_ptr() as *const libc::c_char,
            (first.value),
            (second.value),
            (member),
        )
    });
    let mut values: [i32; 2] = [1, 2];
    let mut p: *mut i32 = values.as_mut_ptr().offset((1) as isize);
    let mut j: i32 = 0;
    let mut q: *mut i32 = (match (
        { 1 },
        &mut (*((&mut p as *mut *mut i32).offset((j.postfix_inc()) as isize))),
    ) {
        (__tmp_24, __tmp_25) => {
            (*__tmp_25) = (*__tmp_25).offset(-(__tmp_24 as isize));
            (*__tmp_25).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            (j),
            (((p) == (values.as_mut_ptr())) as i32),
            (((q) == (values.as_mut_ptr())) as i32),
        )
    });
    let mut x: u32 = 10_u32;
    let mut alias: *mut u32 = (&mut x as *mut u32);
    let mut mutate: FnPtr<fn() -> u32> = lambda_unsafe!(
        {
            let alias: *mut u32 = alias;
        },
        || -> u32 {
            (*alias) = 20_u32;
            return 5_u32;
        }
    );
    match ({ (unsafe { mutate.call() }).clone() }, &mut (x)) {
        (__tmp_26, __tmp_27) => {
            (*__tmp_27) = (((*__tmp_27) as u32).wrapping_add((__tmp_26 as u32))) as u32;
        }
    };
    (unsafe { libc::printf(c"%u\n".as_ptr() as *const libc::c_char, (x)) });
    let mut captured: u32 = 10_u32;
    let mut change: FnPtr<fn() -> u32> = lambda_unsafe!(
        {
            let captured: *mut u32 = &mut captured;
        },
        || -> u32 {
            (*captured) = 20_u32;
            return 5_u32;
        }
    );
    match ({ (unsafe { change.call() }).clone() }, &mut (captured)) {
        (__tmp_28, __tmp_29) => {
            (*__tmp_29) = (((*__tmp_29) as u32).wrapping_add((__tmp_28 as u32))) as u32;
        }
    };
    (unsafe { libc::printf(c"%u\n".as_ptr() as *const libc::c_char, (captured)) });
    let mut outer: i16 = 10_i16;
    let mut ptr: *mut i16 = (&mut outer as *mut i16);
    let mut update: FnPtr<fn() -> i16> = lambda_unsafe!(
        {
            let outer: *mut i16 = &mut outer;
            let ptr: *mut *mut i16 = &mut ptr;
        },
        || -> i16 {
            return (match (
                {
                    {
                        (*(*ptr)) = (-1_i32 as i16);
                        0.5_f64
                    }
                },
                &mut (*outer),
            ) {
                (__tmp_30, __tmp_31) => {
                    (*__tmp_31) = (((*__tmp_31) as f64) + (__tmp_30 as f64)) as i16;
                    (*__tmp_31).clone()
                }
            });
        }
    );
    let mut updated: i32 = ((unsafe { update.call() }) as i32);
    (unsafe {
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (updated),
            (outer as i32),
        )
    });
    let mut flags: [bool; 1] = [false];
    let mut i: i32 = 0;
    let mut result: bool = (match ({ 0.5_f64 }, &mut (flags[(i.postfix_inc()) as usize])) {
        (__tmp_32, __tmp_33) => {
            (*__tmp_33) = (((*__tmp_33) as u8 as f64) + (__tmp_32 as f64)) != 0.0;
            (*__tmp_33).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            (flags[(0) as usize] as i32),
        )
    });
    let mut a: [u32; 2] = [10_u32, 20_u32];
    let ref_: *mut [u32; 2] = &mut a;
    i = 0;
    let mut v: u32 = (match (
        { 5_u32 },
        &mut ((*({
            i.prefix_inc();
            (ref_).clone()
        }))[(0) as usize]),
    ) {
        (__tmp_34, __tmp_35) => {
            (*__tmp_35) = (((*__tmp_35) as u32).wrapping_add((__tmp_34 as u32))) as u32;
            (*__tmp_35).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"%d %u %u %u\n".as_ptr() as *const libc::c_char,
            (i),
            (v),
            (a[(0) as usize]),
            (a[(1) as usize]),
        )
    });
    let mut target: *mut u32 = (&mut v as *mut u32);
    let mut comma: u32 = (match (
        { 1_u32 },
        &mut (*({
            i.prefix_inc();
            (target).clone()
        })),
    ) {
        (__tmp_36, __tmp_37) => {
            (*__tmp_37) = (((*__tmp_37) as u32).wrapping_add((__tmp_36 as u32))) as u32;
            (*__tmp_37).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"%d %u %u\n".as_ptr() as *const libc::c_char,
            (i),
            (comma),
            (*target),
        )
    });
    0
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Slot_7 {
    pub value: *mut u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Index_8 {
    pub value: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Group_9 {
    pub ref_: *mut Index_8,
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const rows_0);
    std::cell::LazyCell::force(&*&raw const global_1);
    std::cell::LazyCell::force(&*&raw const holder_3);
}
