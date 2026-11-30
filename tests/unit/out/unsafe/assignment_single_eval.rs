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
pub static mut selections_5: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
#[repr(C)]
#[derive(FnPtrArg, MoveCtorUnsafe, MoveAssignUnsafe)]
pub struct Temp {
    pub value: Option<Box<u32>>,
}
impl Temp {
    pub unsafe fn get(&mut self) -> *mut u32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut selections_5)).prefix_inc();
        return &mut (*self
            .value
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const u32 as *mut u32));
    }
    pub unsafe fn data(&mut self) -> *mut u32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut selections_5)).prefix_inc();
        return self
            .value
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut u32);
    }
    pub unsafe fn move_from(_a0: *mut Temp) -> Self {
        let mut this = Self {
            value: (*_a0).value.take(),
        };
        this
    }
    pub unsafe fn move_assign(&mut self, _a0: *mut Temp) -> *mut Temp {
        {
            self.value = (*_a0).value.take();
        };
        return &mut (*(self as *mut Temp));
    }
}
impl Default for Temp {
    fn default() -> Self {
        unsafe {
            Temp {
                value: Some(Box::new((10 as u32))),
            }
        }
    }
}
pub unsafe fn read_6(value: *mut u32) -> i32 {
    return ((*value) as i32);
}
pub unsafe fn test_7() {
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
pub unsafe fn test_8() {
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
    (unsafe { test_7() });
    (unsafe { test_8() });
    {
        let mut __tmp_14: Temp;
        match (
            { 5_u32 },
            &mut (*(unsafe {
                Temp::get(
                    &mut (*{
                        __tmp_14 = <Temp>::default();
                        &mut __tmp_14
                    }),
                )
            })),
        ) {
            (__tmp_12, __tmp_13) => {
                (*__tmp_13) = (((*__tmp_13) as u32).wrapping_add((__tmp_12 as u32))) as u32;
            }
        }
    };
    let mut temporary: u32 = {
        let mut __tmp_17: Temp;
        (match (
            { 5_u32 },
            &mut (*(unsafe {
                Temp::data(
                    &mut (*{
                        __tmp_17 = <Temp>::default();
                        &mut __tmp_17
                    }),
                )
            })
            .offset((0) as isize)),
        ) {
            (__tmp_15, __tmp_16) => {
                (*__tmp_16) = (((*__tmp_16) as u32).wrapping_add((__tmp_15 as u32))) as u32;
                (*__tmp_16).clone()
            }
        })
    };
    let mut read_result: i32 = {
        let mut __tmp_18: Temp;
        (unsafe {
            read_6(
                match (
                    { 99_u32 },
                    ((unsafe {
                        Temp::get(
                            &mut (*{
                                __tmp_18 = <Temp>::default();
                                &mut __tmp_18
                            }),
                        )
                    }) as *mut u32),
                ) {
                    (__tmp_20, __tmp_19) => {
                        __tmp_19.write(__tmp_20);
                        __tmp_19
                    }
                },
            )
        })
    };
    (unsafe {
        libc::printf(
            c"%d %u %u\n".as_ptr() as *const libc::c_char,
            (read_result),
            (temporary),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut selections_5)),
        )
    });
    let mut row: i32 = 0;
    let mut nested: u32 = (match (
        { 1_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut rows_0))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut rows_0))
                [(row.postfix_inc()) as usize][(0) as usize]) as usize][(0) as usize]),
    ) {
        (__tmp_21, __tmp_22) => {
            (*__tmp_22) = (((*__tmp_22) as u32).wrapping_add((__tmp_21 as u32))) as u32;
            (*__tmp_22).clone()
        }
    });
    let mut global_result: u32 = (match (
        { (unsafe { mutate_global_2() }) },
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_1)),
    ) {
        (__tmp_23, __tmp_24) => {
            (*__tmp_24) = (((*__tmp_24) as u32).wrapping_add((__tmp_23 as u32))) as u32;
            (*__tmp_24).clone()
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
                        (__tmp_25, __tmp_26) => {
                            (*__tmp_26) =
                                (((*__tmp_26) as u32).wrapping_add((__tmp_25 as u32))) as u32;
                            (*__tmp_26).clone()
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
    let mut slots: [Slot_9; 2] = [Slot_9 { value: &mut index }, Slot_9 { value: &mut other }];
    let mut member: u32 = (match ({ 1_u32 }, &mut (*slots[(index) as usize].value)) {
        (__tmp_27, __tmp_28) => {
            (*__tmp_28) = (((*__tmp_28) as u32).wrapping_add((__tmp_27 as u32))) as u32;
            (*__tmp_28).clone()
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
        (__tmp_29, __tmp_30) => {
            (*__tmp_30) = __tmp_29;
            (*__tmp_30).clone()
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
    let mut first: Index_10 = Index_10 { value: 0_u32 };
    let mut second: Index_10 = Index_10 { value: 77_u32 };
    let mut groups: [Group_11; 2] = [
        Group_11 { ref_: &mut first },
        Group_11 { ref_: &mut second },
    ];
    member = (match (
        { 1_u32 },
        &mut ((*groups[(first.value) as usize].ref_).value),
    ) {
        (__tmp_31, __tmp_32) => {
            (*__tmp_32) = (((*__tmp_32) as u32).wrapping_add((__tmp_31 as u32))) as u32;
            (*__tmp_32).clone()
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
        (__tmp_33, __tmp_34) => {
            (*__tmp_34) = (*__tmp_34).offset(-(__tmp_33 as isize));
            (*__tmp_34).clone()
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
        (__tmp_35, __tmp_36) => {
            (*__tmp_36) = (((*__tmp_36) as u32).wrapping_add((__tmp_35 as u32))) as u32;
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
        (__tmp_37, __tmp_38) => {
            (*__tmp_38) = (((*__tmp_38) as u32).wrapping_add((__tmp_37 as u32))) as u32;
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
                (__tmp_39, __tmp_40) => {
                    (*__tmp_40) = (((*__tmp_40) as f64) + (__tmp_39 as f64)) as i16;
                    (*__tmp_40).clone()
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
        (__tmp_41, __tmp_42) => {
            (*__tmp_42) = (((*__tmp_42) as u8 as f64) + (__tmp_41 as f64)) != 0.0;
            (*__tmp_42).clone()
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
        (__tmp_43, __tmp_44) => {
            (*__tmp_44) = (((*__tmp_44) as u32).wrapping_add((__tmp_43 as u32))) as u32;
            (*__tmp_44).clone()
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
        (__tmp_45, __tmp_46) => {
            (*__tmp_46) = (((*__tmp_46) as u32).wrapping_add((__tmp_45 as u32))) as u32;
            (*__tmp_46).clone()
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
pub struct Slot_9 {
    pub value: *mut u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Index_10 {
    pub value: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Group_11 {
    pub ref_: *mut Index_10,
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const rows_0);
    std::cell::LazyCell::force(&*&raw const global_1);
    std::cell::LazyCell::force(&*&raw const holder_3);
    std::cell::LazyCell::force(&*&raw const selections_5);
}
