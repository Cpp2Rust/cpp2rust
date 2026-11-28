extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    let mut a: [u32; 3] = [10_u32, 20_u32, 30_u32];
    let mut i: i32 = 0;
    match ({ 5_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = (((*__tmp_1) as u32).wrapping_add((__tmp_0 as u32))) as u32;
        }
    };
    (unsafe {
        libc::printf(
            c"void %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
        )
    });
    i = 0;
    let mut sum: u32 = (match ({ 2_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_2, __tmp_3) => {
            (*__tmp_3) = (((*__tmp_3) as u32).wrapping_add((__tmp_2 as u32))) as u32;
            (*__tmp_3).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (sum as i32),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
        )
    });
    i = 0;
    let mut assigned: u32 = (match ({ 99_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_4, __tmp_5) => {
            (*__tmp_5) = __tmp_4;
            (*__tmp_5).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (assigned as i32),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
        )
    });
    let mut plain: u32 = 10_u32;
    plain = (plain).wrapping_add(5_u32);
    let mut plain_result: u32 = ({
        plain = (plain).wrapping_add(2_u32);
        plain
    });
    (unsafe {
        libc::printf(
            c"plain %d %d\n".as_ptr() as *const libc::c_char,
            (plain_result as i32),
            (plain as i32),
        )
    });
    i = 0;
    match (
        {
            {
                i = 1;
                5_u32
            }
        },
        &mut (a[(i) as usize]),
    ) {
        (__tmp_6, __tmp_7) => {
            (*__tmp_7) = (((*__tmp_7) as u32).wrapping_add((__tmp_6 as u32))) as u32;
        }
    };
    (unsafe {
        libc::printf(
            c"rhs target %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
        )
    });
    a[(0) as usize] = 0_u32;
    let mut selected: u32 = (match ({ 1_u32 }, &mut (a[(a[(0) as usize]) as usize])) {
        (__tmp_8, __tmp_9) => {
            (*__tmp_9) = (((*__tmp_9) as u32).wrapping_add((__tmp_8 as u32))) as u32;
            (*__tmp_9).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"self compound %d %d %d\n".as_ptr() as *const libc::c_char,
            (selected as i32),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
        )
    });
    a[(0) as usize] = 0_u32;
    selected = (match ({ 1_u32 }, &mut (a[(a[(0) as usize]) as usize])) {
        (__tmp_10, __tmp_11) => {
            (*__tmp_11) = __tmp_10;
            (*__tmp_11).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"self simple %d %d %d\n".as_ptr() as *const libc::c_char,
            (selected as i32),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
        )
    });
}
pub unsafe fn test_1() {
    let mut a: [i16; 3] = [10_i16, 20_i16, 30_i16];
    let mut i: i32 = 0;
    match ({ 5 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_12, __tmp_13) => {
            (*__tmp_13) = (((*__tmp_13) as i32) + (__tmp_12 as i32)) as i16;
        }
    };
    (unsafe {
        libc::printf(
            c"void %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
        )
    });
    i = 0;
    let mut sum: i16 = (match ({ 2 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_14, __tmp_15) => {
            (*__tmp_15) = (((*__tmp_15) as i32) + (__tmp_14 as i32)) as i16;
            (*__tmp_15).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (sum as i32),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
        )
    });
    i = 0;
    let mut assigned: i16 = (match ({ 99_i16 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_16, __tmp_17) => {
            (*__tmp_17) = __tmp_16;
            (*__tmp_17).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (assigned as i32),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
        )
    });
    let mut plain: i16 = 10_i16;
    plain = ((plain as i32) + 5) as i16;
    let mut plain_result: i16 = ({
        plain = ((plain as i32) + 2) as i16;
        plain
    });
    (unsafe {
        libc::printf(
            c"plain %d %d\n".as_ptr() as *const libc::c_char,
            (plain_result as i32),
            (plain as i32),
        )
    });
    i = 0;
    match (
        {
            ({
                i = 1;
                5_i16
            } as i32)
        },
        &mut (a[(i) as usize]),
    ) {
        (__tmp_18, __tmp_19) => {
            (*__tmp_19) = (((*__tmp_19) as i32) + (__tmp_18 as i32)) as i16;
        }
    };
    (unsafe {
        libc::printf(
            c"rhs target %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
        )
    });
    a[(0) as usize] = 0_i16;
    let mut selected: i16 = (match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
        (__tmp_20, __tmp_21) => {
            (*__tmp_21) = (((*__tmp_21) as i32) + (__tmp_20 as i32)) as i16;
            (*__tmp_21).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"self compound %d %d %d\n".as_ptr() as *const libc::c_char,
            (selected as i32),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
        )
    });
    a[(0) as usize] = 0_i16;
    selected = (match ({ 1_i16 }, &mut (a[(a[(0) as usize]) as usize])) {
        (__tmp_22, __tmp_23) => {
            (*__tmp_23) = __tmp_22;
            (*__tmp_23).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"self simple %d %d %d\n".as_ptr() as *const libc::c_char,
            (selected as i32),
            (a[(0) as usize] as i32),
            (a[(1) as usize] as i32),
        )
    });
}
pub unsafe fn test_2() {
    let mut a: [i32; 3] = [10, 20, 30];
    let mut i: i32 = 0;
    a[(i.postfix_inc()) as usize] += 5;
    (unsafe {
        libc::printf(
            c"void %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (a[(0) as usize]),
            (a[(1) as usize]),
        )
    });
    i = 0;
    let mut sum: i32 = (match ({ 2 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_24, __tmp_25) => {
            (*__tmp_25) = (((*__tmp_25) as i32) + (__tmp_24 as i32)) as i32;
            (*__tmp_25).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (sum),
            (a[(0) as usize]),
            (a[(1) as usize]),
        )
    });
    i = 0;
    let mut assigned: i32 = (match ({ 99 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_26, __tmp_27) => {
            (*__tmp_27) = __tmp_26;
            (*__tmp_27).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (assigned),
            (a[(0) as usize]),
            (a[(1) as usize]),
        )
    });
    let mut plain: i32 = 10;
    plain += 5;
    let mut plain_result: i32 = ({
        plain += 2;
        plain
    });
    (unsafe {
        libc::printf(
            c"plain %d %d\n".as_ptr() as *const libc::c_char,
            (plain_result),
            (plain),
        )
    });
    i = 0;
    a[(i) as usize] += {
        i = 1;
        5
    };
    (unsafe {
        libc::printf(
            c"rhs target %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (a[(0) as usize]),
            (a[(1) as usize]),
        )
    });
    a[(0) as usize] = 0;
    let mut selected: i32 = (match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
        (__tmp_28, __tmp_29) => {
            (*__tmp_29) = (((*__tmp_29) as i32) + (__tmp_28 as i32)) as i32;
            (*__tmp_29).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"self compound %d %d %d\n".as_ptr() as *const libc::c_char,
            (selected),
            (a[(0) as usize]),
            (a[(1) as usize]),
        )
    });
    a[(0) as usize] = 0;
    selected = (match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
        (__tmp_30, __tmp_31) => {
            (*__tmp_31) = __tmp_30;
            (*__tmp_31).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"self simple %d %d %d\n".as_ptr() as *const libc::c_char,
            (selected),
            (a[(0) as usize]),
            (a[(1) as usize]),
        )
    });
}
pub unsafe fn test_comma_3() {
    let mut x: u32 = 10_u32;
    let mut i: i32 = 0;
    match (
        { 5_u32 },
        &mut (*({
            i.prefix_inc();
            &mut x
        })),
    ) {
        (__tmp_32, __tmp_33) => {
            (*__tmp_33) = (((*__tmp_33) as u32).wrapping_add((__tmp_32 as u32))) as u32;
        }
    };
    (unsafe {
        libc::printf(
            c"direct void %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (x as i32),
        )
    });
    let mut result: u32 = (match (
        { 2_u32 },
        &mut (*({
            i.prefix_inc();
            &mut x
        })),
    ) {
        (__tmp_34, __tmp_35) => {
            (*__tmp_35) = (((*__tmp_35) as u32).wrapping_add((__tmp_34 as u32))) as u32;
            (*__tmp_35).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"direct compound %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            (x as i32),
        )
    });
    result = (match (
        { 99_u32 },
        &mut (*({
            i.prefix_inc();
            &mut x
        })),
    ) {
        (__tmp_36, __tmp_37) => {
            (*__tmp_37) = __tmp_36;
            (*__tmp_37).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"direct simple %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            (x as i32),
        )
    });
    let mut p: *mut u32 = (&mut x as *mut u32);
    match (
        { 5_u32 },
        &mut (*({
            i.prefix_inc();
            (p).clone()
        })),
    ) {
        (__tmp_38, __tmp_39) => {
            (*__tmp_39) = (((*__tmp_39) as u32).wrapping_add((__tmp_38 as u32))) as u32;
        }
    };
    (unsafe {
        libc::printf(
            c"indirect void %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            ((*p) as i32),
        )
    });
    result = (match (
        { 2_u32 },
        &mut (*({
            i.prefix_inc();
            (p).clone()
        })),
    ) {
        (__tmp_40, __tmp_41) => {
            (*__tmp_41) = (((*__tmp_41) as u32).wrapping_add((__tmp_40 as u32))) as u32;
            (*__tmp_41).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"indirect compound %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            ((*p) as i32),
        )
    });
    result = (match (
        { 99_u32 },
        &mut (*({
            i.prefix_inc();
            (p).clone()
        })),
    ) {
        (__tmp_42, __tmp_43) => {
            (*__tmp_43) = __tmp_42;
            (*__tmp_43).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"indirect simple %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            ((*p) as i32),
        )
    });
}
pub unsafe fn test_comma_4() {
    let mut x: i16 = 10_i16;
    let mut i: i32 = 0;
    match (
        { 5 },
        &mut (*({
            i.prefix_inc();
            &mut x
        })),
    ) {
        (__tmp_44, __tmp_45) => {
            (*__tmp_45) = (((*__tmp_45) as i32) + (__tmp_44 as i32)) as i16;
        }
    };
    (unsafe {
        libc::printf(
            c"direct void %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (x as i32),
        )
    });
    let mut result: i16 = (match (
        { 2 },
        &mut (*({
            i.prefix_inc();
            &mut x
        })),
    ) {
        (__tmp_46, __tmp_47) => {
            (*__tmp_47) = (((*__tmp_47) as i32) + (__tmp_46 as i32)) as i16;
            (*__tmp_47).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"direct compound %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            (x as i32),
        )
    });
    result = (match (
        { 99_i16 },
        &mut (*({
            i.prefix_inc();
            &mut x
        })),
    ) {
        (__tmp_48, __tmp_49) => {
            (*__tmp_49) = __tmp_48;
            (*__tmp_49).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"direct simple %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            (x as i32),
        )
    });
    let mut p: *mut i16 = (&mut x as *mut i16);
    match (
        { 5 },
        &mut (*({
            i.prefix_inc();
            (p).clone()
        })),
    ) {
        (__tmp_50, __tmp_51) => {
            (*__tmp_51) = (((*__tmp_51) as i32) + (__tmp_50 as i32)) as i16;
        }
    };
    (unsafe {
        libc::printf(
            c"indirect void %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            ((*p) as i32),
        )
    });
    result = (match (
        { 2 },
        &mut (*({
            i.prefix_inc();
            (p).clone()
        })),
    ) {
        (__tmp_52, __tmp_53) => {
            (*__tmp_53) = (((*__tmp_53) as i32) + (__tmp_52 as i32)) as i16;
            (*__tmp_53).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"indirect compound %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            ((*p) as i32),
        )
    });
    result = (match (
        { 99_i16 },
        &mut (*({
            i.prefix_inc();
            (p).clone()
        })),
    ) {
        (__tmp_54, __tmp_55) => {
            (*__tmp_55) = __tmp_54;
            (*__tmp_55).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"indirect simple %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            ((*p) as i32),
        )
    });
}
pub unsafe fn test_reference_members_5() {
    let mut index: u32 = 0_u32;
    let mut other: u32 = 77_u32;
    let mut a: [Slot_6; 2] = [Slot_6 { value: &mut index }, Slot_6 { value: &mut other }];
    match ({ 1_u32 }, &mut (*a[(index) as usize].value)) {
        (__tmp_56, __tmp_57) => {
            (*__tmp_57) = (((*__tmp_57) as u32).wrapping_add((__tmp_56 as u32))) as u32;
        }
    };
    (unsafe {
        libc::printf(
            c"reference void %d %d\n".as_ptr() as *const libc::c_char,
            (index as i32),
            (other as i32),
        )
    });
    index = 0_u32;
    let mut result: u32 = (match ({ 1_u32 }, &mut (*a[(index) as usize].value)) {
        (__tmp_58, __tmp_59) => {
            (*__tmp_59) = (((*__tmp_59) as u32).wrapping_add((__tmp_58 as u32))) as u32;
            (*__tmp_59).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference compound %d %d %d\n".as_ptr() as *const libc::c_char,
            (index as i32),
            (other as i32),
            (result as i32),
        )
    });
    index = 0_u32;
    result = (match ({ 1_u32 }, &mut (*a[(index) as usize].value)) {
        (__tmp_60, __tmp_61) => {
            (*__tmp_61) = __tmp_60;
            (*__tmp_61).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference simple %d %d %d\n".as_ptr() as *const libc::c_char,
            (index as i32),
            (other as i32),
            (result as i32),
        )
    });
    index = 0_u32;
    result = (match ({ 1_u32 }, &mut (*a[(index.postfix_inc()) as usize].value)) {
        (__tmp_62, __tmp_63) => {
            (*__tmp_63) = (((*__tmp_63) as u32).wrapping_add((__tmp_62 as u32))) as u32;
            (*__tmp_63).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference effect %d %d %d\n".as_ptr() as *const libc::c_char,
            (index as i32),
            (other as i32),
            (result as i32),
        )
    });
    index = 0_u32;
    result = (match (
        {
            {
                index = 1_u32;
                2_u32
            }
        },
        &mut (*a[(index) as usize].value),
    ) {
        (__tmp_64, __tmp_65) => {
            (*__tmp_65) = (((*__tmp_65) as u32).wrapping_add((__tmp_64 as u32))) as u32;
            (*__tmp_65).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference rhs %d %d %d\n".as_ptr() as *const libc::c_char,
            (index as i32),
            (other as i32),
            (result as i32),
        )
    });
}
pub unsafe fn test_reference_members_7() {
    let mut index: i16 = 0_i16;
    let mut other: i16 = 77_i16;
    let mut a: [Slot_8; 2] = [Slot_8 { value: &mut index }, Slot_8 { value: &mut other }];
    match ({ 1 }, &mut (*a[(index) as usize].value)) {
        (__tmp_66, __tmp_67) => {
            (*__tmp_67) = (((*__tmp_67) as i32) + (__tmp_66 as i32)) as i16;
        }
    };
    (unsafe {
        libc::printf(
            c"reference void %d %d\n".as_ptr() as *const libc::c_char,
            (index as i32),
            (other as i32),
        )
    });
    index = 0_i16;
    let mut result: i16 = (match ({ 1 }, &mut (*a[(index) as usize].value)) {
        (__tmp_68, __tmp_69) => {
            (*__tmp_69) = (((*__tmp_69) as i32) + (__tmp_68 as i32)) as i16;
            (*__tmp_69).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference compound %d %d %d\n".as_ptr() as *const libc::c_char,
            (index as i32),
            (other as i32),
            (result as i32),
        )
    });
    index = 0_i16;
    result = (match ({ 1_i16 }, &mut (*a[(index) as usize].value)) {
        (__tmp_70, __tmp_71) => {
            (*__tmp_71) = __tmp_70;
            (*__tmp_71).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference simple %d %d %d\n".as_ptr() as *const libc::c_char,
            (index as i32),
            (other as i32),
            (result as i32),
        )
    });
    index = 0_i16;
    result = (match ({ 1 }, &mut (*a[(index.postfix_inc()) as usize].value)) {
        (__tmp_72, __tmp_73) => {
            (*__tmp_73) = (((*__tmp_73) as i32) + (__tmp_72 as i32)) as i16;
            (*__tmp_73).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference effect %d %d %d\n".as_ptr() as *const libc::c_char,
            (index as i32),
            (other as i32),
            (result as i32),
        )
    });
    index = 0_i16;
    result = (match (
        {
            ({
                index = 1_i16;
                2_i16
            } as i32)
        },
        &mut (*a[(index) as usize].value),
    ) {
        (__tmp_74, __tmp_75) => {
            (*__tmp_75) = (((*__tmp_75) as i32) + (__tmp_74 as i32)) as i16;
            (*__tmp_75).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference rhs %d %d %d\n".as_ptr() as *const libc::c_char,
            (index as i32),
            (other as i32),
            (result as i32),
        )
    });
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Slot_6 {
    pub value: *mut u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Slot_8 {
    pub value: *mut i16,
}
pub unsafe fn test_reference_pointer_9() {
    let mut p: *mut Node_10 = std::ptr::null_mut();
    let mut q: *mut Node_10 = std::ptr::null_mut();
    let mut first: Node_10 = Node_10 { link: &mut p };
    let mut second: Node_10 = Node_10 { link: &mut q };
    p = (&mut first as *mut Node_10);
    q = (&mut first as *mut Node_10);
    let mut result: *mut Node_10 = (match ({ (&mut second as *mut Node_10) }, &mut (*(*p).link)) {
        (__tmp_76, __tmp_77) => {
            (*__tmp_77) = __tmp_76;
            (*__tmp_77).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference pointer %d %d\n".as_ptr() as *const libc::c_char,
            (((p) == (&mut second as *mut Node_10)) as i32),
            (((result) == (&mut second as *mut Node_10)) as i32),
        )
    });
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Node_10 {
    pub link: *mut *mut Node_10,
}
pub unsafe fn test_reference_subfields_11() {
    let mut index: Index_12 = Index_12 { value: 0_u32 };
    let mut other: Index_12 = Index_12 { value: 77_u32 };
    let mut a: [Slot_13; 2] = [Slot_13 { ref_: &mut index }, Slot_13 { ref_: &mut other }];
    let mut result: u32 = (match ({ 1_u32 }, &mut ((*a[(index.value) as usize].ref_).value)) {
        (__tmp_78, __tmp_79) => {
            (*__tmp_79) = (((*__tmp_79) as u32).wrapping_add((__tmp_78 as u32))) as u32;
            (*__tmp_79).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference subfield compound %d %d %d\n".as_ptr() as *const libc::c_char,
            (result as i32),
            (index.value as i32),
            (other.value as i32),
        )
    });
    index.value = 0_u32;
    result = (match ({ 1_u32 }, &mut ((*a[(index.value) as usize].ref_).value)) {
        (__tmp_80, __tmp_81) => {
            (*__tmp_81) = __tmp_80;
            (*__tmp_81).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference subfield simple %d %d %d\n".as_ptr() as *const libc::c_char,
            (result as i32),
            (index.value as i32),
            (other.value as i32),
        )
    });
}
pub unsafe fn test_reference_subfields_14() {
    let mut index: Index_15 = Index_15 { value: 0_i16 };
    let mut other: Index_15 = Index_15 { value: 77_i16 };
    let mut a: [Slot_16; 2] = [Slot_16 { ref_: &mut index }, Slot_16 { ref_: &mut other }];
    let mut result: i16 = (match ({ 1 }, &mut ((*a[(index.value) as usize].ref_).value)) {
        (__tmp_82, __tmp_83) => {
            (*__tmp_83) = (((*__tmp_83) as i32) + (__tmp_82 as i32)) as i16;
            (*__tmp_83).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference subfield compound %d %d %d\n".as_ptr() as *const libc::c_char,
            (result as i32),
            (index.value as i32),
            (other.value as i32),
        )
    });
    index.value = 0_i16;
    result = (match ({ 1_i16 }, &mut ((*a[(index.value) as usize].ref_).value)) {
        (__tmp_84, __tmp_85) => {
            (*__tmp_85) = __tmp_84;
            (*__tmp_85).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"reference subfield simple %d %d %d\n".as_ptr() as *const libc::c_char,
            (result as i32),
            (index.value as i32),
            (other.value as i32),
        )
    });
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Index_12 {
    pub value: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Slot_13 {
    pub ref_: *mut Index_12,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Index_15 {
    pub value: i16,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Slot_16 {
    pub ref_: *mut Index_15,
}
pub unsafe fn test_captured_alias_17() {
    let mut x: i16 = 10_i16;
    let mut p: *mut i16 = (&mut x as *mut i16);
    let mut f: FnPtr<fn() -> i16> = lambda_unsafe!(
        {
            let x: *mut i16 = &mut x;
            let p: *mut *mut i16 = &mut p;
        },
        || -> i16 {
            return (match (
                {
                    {
                        (*(*p)) = (-1_i32 as i16);
                        0.5_f64
                    }
                },
                &mut (*x),
            ) {
                (__tmp_86, __tmp_87) => {
                    (*__tmp_87) = (((*__tmp_87) as f64) + (__tmp_86 as f64)) as i16;
                    (*__tmp_87).clone()
                }
            });
        }
    );
    let mut result: i32 = ((unsafe { f.call() }) as i32);
    (unsafe {
        libc::printf(
            c"captured outer alias %d %d\n".as_ptr() as *const libc::c_char,
            (result),
            (x as i32),
        )
    });
}
pub static mut global_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 10 });
pub unsafe fn observe_global_19(mut assigned: i32) -> i32 {
    return ((assigned) + (*std::cell::LazyCell::force_mut(&mut *&raw mut global_18)));
}
pub unsafe fn observe_20(mut assigned: i32, mut stored: *const i32) -> i32 {
    return ((assigned) + (*stored));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct GlobalRecord_Inner {
    pub value: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct GlobalRecord {
    pub inner: GlobalRecord_Inner,
}
pub static mut global_record_21: std::cell::LazyCell<GlobalRecord> =
    std::cell::LazyCell::new(|| unsafe {
        GlobalRecord {
            inner: GlobalRecord_Inner { value: 10 },
        }
    });
pub unsafe fn observe_record_22(mut assigned: i32) -> i32 {
    return ((assigned)
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_record_21))
            .inner
            .value));
}
pub static mut targets_23: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [10, 20] });
pub static mut cursor_24: std::cell::LazyCell<*mut i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut targets_23)).as_mut_ptr()
});
pub unsafe fn test_borrows_25() {
    (unsafe {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (unsafe {
                observe_global_19({
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_18)) = 99;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_18))
                })
            }),
        )
    });
    (unsafe {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (unsafe {
                observe_global_19({
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_18)) += 5;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_18))
                })
            }),
        )
    });
    (unsafe {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (unsafe {
                observe_global_19({
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_18)) = (unsafe {
                        observe_20(
                            0,
                            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_18))
                                as *mut i32)
                                .cast_const(),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_18))
                })
            }),
        )
    });
    let mut assigned: i32 = ((match (
        {
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_26)) = (-1_i32 as i16);
                0.5_f64
            }
        },
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_26)),
    ) {
        (__tmp_88, __tmp_89) => {
            (*__tmp_89) = (((*__tmp_89) as f64) + (__tmp_88 as f64)) as i16;
            (*__tmp_89).clone()
        }
    }) as i32);
    (unsafe {
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (assigned),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_26)) as i32),
        )
    });
    let mut aliased: i16 = 10_i16;
    let mut alias: *mut i16 = (&mut aliased as *mut i16);
    assigned = ((match (
        {
            {
                (*alias) = (-1_i32 as i16);
                0.5_f64
            }
        },
        &mut (aliased),
    ) {
        (__tmp_90, __tmp_91) => {
            (*__tmp_91) = (((*__tmp_91) as f64) + (__tmp_90 as f64)) as i16;
            (*__tmp_91).clone()
        }
    }) as i32);
    (unsafe {
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (assigned),
            (aliased as i32),
        )
    });
    let mut enabled: bool = (match (
        {
            {
                (unsafe {
                    observe_20(
                        0,
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_18))
                            as *mut i32)
                            .cast_const(),
                    )
                });
                0.5_f64
            }
        },
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_27)),
    ) {
        (__tmp_92, __tmp_93) => {
            (*__tmp_93) = (((*__tmp_93) as u8 as f64) + (__tmp_92 as f64)) != 0.0;
            (*__tmp_93).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (enabled as i32),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut flag_27)) as i32),
        )
    });
    (unsafe {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (unsafe {
                observe_record_22(
                    match (
                        { 99 },
                        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_record_21))
                            .inner
                            .value),
                    ) {
                        (__tmp_94, __tmp_95) => {
                            (*__tmp_95) = __tmp_94;
                            (*__tmp_95).clone()
                        }
                    },
                )
            }),
        )
    });
    let mut shifted: *mut i32 = (match (
        {
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_24)) =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut targets_23))
                        .as_mut_ptr()
                        .offset((1) as isize);
                1
            }
        },
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_24)),
    ) {
        (__tmp_96, __tmp_97) => {
            (*__tmp_97) = (*__tmp_97).offset(-(__tmp_96 as isize));
            (*__tmp_97).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_24))
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut targets_23)).as_mut_ptr()))
                as i32),
            (((shifted) == (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_24))) as i32),
        )
    });
    let mut local: i32 = 10;
    (unsafe {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (unsafe {
                let _assigned: i32 = {
                    local = 99;
                    local
                };
                let _stored: *const i32 = (&mut local as *mut i32).cast_const();
                observe_20(_assigned, _stored)
            }),
        )
    });
    (unsafe {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (unsafe {
                let _assigned: i32 = {
                    local += 5;
                    local
                };
                let _stored: *const i32 = (&mut local as *mut i32).cast_const();
                observe_20(_assigned, _stored)
            }),
        )
    });
    let mut record: Record_28 = Record_28 { value: 10 };
    (unsafe {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (unsafe {
                let _assigned: i32 = {
                    record.value = 99;
                    record.value
                };
                let _stored: *const i32 = (&mut record.value as *mut i32).cast_const();
                observe_20(_assigned, _stored)
            }),
        )
    });
    (unsafe {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (unsafe {
                let _assigned: i32 = {
                    record.value += 5;
                    record.value
                };
                let _stored: *const i32 = (&mut record.value as *mut i32).cast_const();
                observe_20(_assigned, _stored)
            }),
        )
    });
    let mut first: Link_29 = <Link_29>::default();
    first = Link_29 {
        next: (&mut first as *mut Link_29),
    };
    let mut second: Link_29 = Link_29 {
        next: (&mut first as *mut Link_29),
    };
    let selector: *mut *mut Link_29 = &mut first.next;
    let mut selected: *mut Link_29 = (match (
        { (&mut second as *mut Link_29) },
        &mut ((*(*selector)).next),
    ) {
        (__tmp_98, __tmp_99) => {
            (*__tmp_99) = __tmp_98;
            (*__tmp_99).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (((selected) == (&mut second as *mut Link_29)) as i32),
            (((first.next) == (&mut second as *mut Link_29)) as i32),
        )
    });
    let mut values: Vec<i32> = vec![10; 1_usize];
    (unsafe {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (unsafe {
                let _assigned: i32 = {
                    values[(0_usize)] = 99;
                    values[(0_usize)]
                };
                let _stored: *const i32 = (&mut values[(0_usize)] as *mut i32).cast_const();
                observe_20(_assigned, _stored)
            }),
        )
    });
    (unsafe {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (unsafe {
                let _assigned: i32 = {
                    values[(0_usize)] += 5;
                    values[(0_usize)]
                };
                let _stored: *const i32 = (&mut values[(0_usize)] as *mut i32).cast_const();
                observe_20(_assigned, _stored)
            }),
        )
    });
}
static mut promoted_26: std::cell::LazyCell<i16> = std::cell::LazyCell::new(|| unsafe { 10_i16 });
static mut flag_27: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Record_28 {
    pub value: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Link_29 {
    pub next: *mut Link_29,
}
pub static mut selected_values_30: std::cell::LazyCell<[u32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32, 20_u32, 30_u32] });
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct IndexedBinding {}
impl IndexedBinding {
    pub unsafe fn get_1_0(&mut self) -> *mut u32 {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut selected_values_30))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut selected_values_30))[(0) as usize])
                as usize];
    }
}
pub unsafe fn test_binding_31() {
    let mut owner: IndexedBinding = <IndexedBinding>::default();
    let __decomp_32: *mut IndexedBinding = &mut owner;
    let value: *mut u32 = (unsafe { IndexedBinding::get_1_0(&mut (*__decomp_32)) });
    let mut result: u32 = (match (
        { 1_u32 },
        &mut (*(unsafe { IndexedBinding::get_1_0(&mut (*__decomp_32)) })),
    ) {
        (__tmp_100, __tmp_101) => {
            (*__tmp_101) = (((*__tmp_101) as u32).wrapping_add((__tmp_100 as u32))) as u32;
            (*__tmp_101).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"binding compound %u %u\n".as_ptr() as *const libc::c_char,
            (result),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut selected_values_30))[(0) as usize]),
        )
    });
}
pub static mut initializer_target_33: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 10_u32 });
pub unsafe fn mutate_initializer_34() -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_33)) = 20_u32;
    return 1_u32;
}
pub static mut initializer_result_35: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe {
        (match (
            { (unsafe { mutate_initializer_34() }) },
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_33)),
        ) {
            (__tmp_102, __tmp_103) => {
                (*__tmp_103) = (((*__tmp_103) as u32).wrapping_add((__tmp_102 as u32))) as u32;
                (*__tmp_103).clone()
            }
        })
    });
pub unsafe fn test_alias_scopes_36(mut parameter: i16) {
    let mut p: *mut i16 = (&mut parameter as *mut i16);
    let mut result: i16 = (match (
        {
            {
                (*p) = (-1_i32 as i16);
                0.5_f64
            }
        },
        &mut (parameter),
    ) {
        (__tmp_104, __tmp_105) => {
            (*__tmp_105) = (((*__tmp_105) as f64) + (__tmp_104 as f64)) as i16;
            (*__tmp_105).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"parameter %d %d\n".as_ptr() as *const libc::c_char,
            (result as i32),
            (parameter as i32),
        )
    });
    let mut local: i16 = 10_i16;
    let mut mutate: FnPtr<fn() -> f64> = lambda_unsafe!(
        {
            let local: *mut i16 = &mut local;
        },
        || -> f64 {
            (*local) = (-1_i32 as i16);
            return 0.5_f64;
        }
    );
    result = (match ({ (unsafe { mutate.call() }).clone() }, &mut (local)) {
        (__tmp_106, __tmp_107) => {
            (*__tmp_107) = (((*__tmp_107) as f64) + (__tmp_106 as f64)) as i16;
            (*__tmp_107).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"capture %d %d\n".as_ptr() as *const libc::c_char,
            (result as i32),
            (local as i32),
        )
    });
    (unsafe {
        libc::printf(
            c"initializer %u %u\n".as_ptr() as *const libc::c_char,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_result_35)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_33)),
        )
    });
}
pub unsafe fn test_boxed_array_37() {
    let mut a: [u32; 3] = [0_u32, 20_u32, 30_u32];
    let mut p: *mut u32 = a.as_mut_ptr();
    let mut i: i32 = 0;
    let mut result: u32 = (match (
        { 1_u32 },
        &mut (a[(a[(i.postfix_inc()) as usize]) as usize]),
    ) {
        (__tmp_108, __tmp_109) => {
            (*__tmp_109) = (((*__tmp_109) as u32).wrapping_add((__tmp_108 as u32))) as u32;
            (*__tmp_109).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"boxed compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            (a[(0) as usize] as i32),
            ((*p) as i32),
        )
    });
    a[(0) as usize] = 0_u32;
    i = 0;
    result = (match (
        { 1_u32 },
        &mut (a[(a[(i.postfix_inc()) as usize]) as usize]),
    ) {
        (__tmp_110, __tmp_111) => {
            (*__tmp_111) = __tmp_110;
            (*__tmp_111).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"boxed simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            (a[(0) as usize] as i32),
            ((*p) as i32),
        )
    });
    result = (match (
        { 1_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_38))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_38))[(0) as usize]) as usize]),
    ) {
        (__tmp_112, __tmp_113) => {
            (*__tmp_113) = (((*__tmp_113) as u32).wrapping_add((__tmp_112 as u32))) as u32;
            (*__tmp_113).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"static array %d %d\n".as_ptr() as *const libc::c_char,
            (result as i32),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_38))[(0) as usize] as i32),
        )
    });
}
pub unsafe fn test_boxed_array_39() {
    let mut a: [i16; 3] = [0_i16, 20_i16, 30_i16];
    let mut p: *mut i16 = a.as_mut_ptr();
    let mut i: i32 = 0;
    let mut result: i16 = (match ({ 1 }, &mut (a[(a[(i.postfix_inc()) as usize]) as usize])) {
        (__tmp_114, __tmp_115) => {
            (*__tmp_115) = (((*__tmp_115) as i32) + (__tmp_114 as i32)) as i16;
            (*__tmp_115).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"boxed compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            (a[(0) as usize] as i32),
            ((*p) as i32),
        )
    });
    a[(0) as usize] = 0_i16;
    i = 0;
    result = (match (
        { 1_i16 },
        &mut (a[(a[(i.postfix_inc()) as usize]) as usize]),
    ) {
        (__tmp_116, __tmp_117) => {
            (*__tmp_117) = __tmp_116;
            (*__tmp_117).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"boxed simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (result as i32),
            (a[(0) as usize] as i32),
            ((*p) as i32),
        )
    });
    result = (match (
        { 1 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_40))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_40))[(0) as usize]) as usize]),
    ) {
        (__tmp_118, __tmp_119) => {
            (*__tmp_119) = (((*__tmp_119) as i32) + (__tmp_118 as i32)) as i16;
            (*__tmp_119).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"static array %d %d\n".as_ptr() as *const libc::c_char,
            (result as i32),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_40))[(0) as usize] as i32),
        )
    });
}
static mut saved_38: std::cell::LazyCell<[u32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32, 20_u32, 30_u32] });
static mut saved_40: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 20_i16, 30_i16] });
pub static mut global_array_41: std::cell::LazyCell<[u32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32, 20_u32, 30_u32] });
pub static mut global_rows_42: std::cell::LazyCell<[[u32; 2]; 2]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u32, 10_u32], [20_u32, 30_u32]] });
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct IndexedMember {
    pub key: i32,
    pub value: u32,
    pub promoted: i16,
}
pub static mut global_members_43: std::cell::LazyCell<[IndexedMember; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            IndexedMember {
                key: 0,
                value: 10_u32,
                promoted: 10_i16,
            },
            IndexedMember {
                key: 1,
                value: 20_u32,
                promoted: 20_i16,
            },
        ]
    });
pub unsafe fn test_local_members_44() {
    let mut a: [IndexedMember; 2] = [
        IndexedMember {
            key: 0,
            value: 10_u32,
            promoted: 10_i16,
        },
        IndexedMember {
            key: 1,
            value: 20_u32,
            promoted: 20_i16,
        },
    ];
    let mut p: *mut IndexedMember = a.as_mut_ptr();
    let mut i: i32 = 0;
    let mut result: u32 = (match (
        { 1_u32 },
        &mut (a[(a[(i.postfix_inc()) as usize].key) as usize].value),
    ) {
        (__tmp_120, __tmp_121) => {
            (*__tmp_121) = (((*__tmp_121) as u32).wrapping_add((__tmp_120 as u32))) as u32;
            (*__tmp_121).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"member unsigned %d %u %u %u\n".as_ptr() as *const libc::c_char,
            (i),
            (result),
            (a[(0) as usize].value),
            (a[(1) as usize].value),
        )
    });
    i = 0;
    match (
        { 1 },
        &mut (a[(a[(i.postfix_inc()) as usize].key) as usize].promoted),
    ) {
        (__tmp_122, __tmp_123) => {
            (*__tmp_123) = (((*__tmp_123) as i32) + (__tmp_122 as i32)) as i16;
        }
    };
    (unsafe {
        libc::printf(
            c"member promoted %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            (a[(0) as usize].promoted as i32),
            (a[(1) as usize].promoted as i32),
        )
    });
    i = 0;
    result = (match (
        { 99_u32 },
        &mut (a[(a[(i.postfix_inc()) as usize].key) as usize].value),
    ) {
        (__tmp_124, __tmp_125) => {
            (*__tmp_125) = __tmp_124;
            (*__tmp_125).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"member simple %d %u %u %u\n".as_ptr() as *const libc::c_char,
            (i),
            (result),
            (a[(0) as usize].value),
            (a[(1) as usize].value),
        )
    });
    (unsafe {
        libc::printf(
            c"member alias %u\n".as_ptr() as *const libc::c_char,
            ((*p).value),
        )
    });
}
pub unsafe fn test_global_members_45() {
    let mut i: i32 = 0;
    let mut result: u32 = (match (
        { 1_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_43))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_43))
                [(i.postfix_inc()) as usize]
                .key) as usize]
            .value),
    ) {
        (__tmp_126, __tmp_127) => {
            (*__tmp_127) = (((*__tmp_127) as u32).wrapping_add((__tmp_126 as u32))) as u32;
            (*__tmp_127).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"member unsigned %d %u %u %u\n".as_ptr() as *const libc::c_char,
            (i),
            (result),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_43))[(0) as usize]
                .value),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_43))[(1) as usize]
                .value),
        )
    });
    i = 0;
    match (
        { 1 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_43))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_43))
                [(i.postfix_inc()) as usize]
                .key) as usize]
            .promoted),
    ) {
        (__tmp_128, __tmp_129) => {
            (*__tmp_129) = (((*__tmp_129) as i32) + (__tmp_128 as i32)) as i16;
        }
    };
    (unsafe {
        libc::printf(
            c"member promoted %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_43))[(0) as usize]
                .promoted as i32),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_43))[(1) as usize]
                .promoted as i32),
        )
    });
    i = 0;
    result = (match (
        { 99_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_43))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_43))
                [(i.postfix_inc()) as usize]
                .key) as usize]
            .value),
    ) {
        (__tmp_130, __tmp_131) => {
            (*__tmp_131) = __tmp_130;
            (*__tmp_131).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"member simple %d %u %u %u\n".as_ptr() as *const libc::c_char,
            (i),
            (result),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_43))[(0) as usize]
                .value),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_43))[(1) as usize]
                .value),
        )
    });
}
pub unsafe fn test_static_members_46() {
    let mut i: i32 = 0;
    let mut result: u32 = (match (
        { 1_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_47))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut a_47))[(i.postfix_inc()) as usize]
                .key) as usize]
            .value),
    ) {
        (__tmp_132, __tmp_133) => {
            (*__tmp_133) = (((*__tmp_133) as u32).wrapping_add((__tmp_132 as u32))) as u32;
            (*__tmp_133).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"member unsigned %d %u %u %u\n".as_ptr() as *const libc::c_char,
            (i),
            (result),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_47))[(0) as usize].value),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_47))[(1) as usize].value),
        )
    });
    i = 0;
    match (
        { 1 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_47))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut a_47))[(i.postfix_inc()) as usize]
                .key) as usize]
            .promoted),
    ) {
        (__tmp_134, __tmp_135) => {
            (*__tmp_135) = (((*__tmp_135) as i32) + (__tmp_134 as i32)) as i16;
        }
    };
    (unsafe {
        libc::printf(
            c"member promoted %d %d %d\n".as_ptr() as *const libc::c_char,
            (i),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_47))[(0) as usize].promoted as i32),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_47))[(1) as usize].promoted as i32),
        )
    });
    i = 0;
    result = (match (
        { 99_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_47))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut a_47))[(i.postfix_inc()) as usize]
                .key) as usize]
            .value),
    ) {
        (__tmp_136, __tmp_137) => {
            (*__tmp_137) = __tmp_136;
            (*__tmp_137).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"member simple %d %u %u %u\n".as_ptr() as *const libc::c_char,
            (i),
            (result),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_47))[(0) as usize].value),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_47))[(1) as usize].value),
        )
    });
}
static mut a_47: std::cell::LazyCell<[IndexedMember; 2]> = std::cell::LazyCell::new(|| unsafe {
    [
        IndexedMember {
            key: 0,
            value: 10_u32,
            promoted: 10_i16,
        },
        IndexedMember {
            key: 1,
            value: 20_u32,
            promoted: 20_i16,
        },
    ]
});
pub static mut scoped_values_48: std::cell::LazyCell<[u32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [10_u32, 20_u32] });
pub static mut scoped_pointers_49: std::cell::LazyCell<[*mut u32; 1]> =
    std::cell::LazyCell::new(|| unsafe {
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_48)).as_mut_ptr()]
    });
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct PointerSelector {
    pub ptr: *mut u32,
}
pub static mut scoped_record_50: std::cell::LazyCell<PointerSelector> =
    std::cell::LazyCell::new(|| unsafe {
        PointerSelector {
            ptr: (*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_48)).as_mut_ptr(),
        }
    });
pub unsafe fn test_scoped_pointer_selectors_51() {
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut a: u32 = (match (
        { 3_u32 },
        &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_pointers_49))[(i) as usize]
            .offset((j) as isize)),
    ) {
        (__tmp_138, __tmp_139) => {
            (*__tmp_139) = __tmp_138;
            (*__tmp_139).clone()
        }
    });
    let mut b: u32 = (match (
        { 4_u32 },
        &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut saved_52))[(i) as usize]
            .offset((j) as isize)),
    ) {
        (__tmp_140, __tmp_141) => {
            (*__tmp_141) = __tmp_140;
            (*__tmp_141).clone()
        }
    });
    let mut c: u32 = (match (
        { 5_u32 },
        &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_record_50))
            .ptr
            .offset((j) as isize)),
    ) {
        (__tmp_142, __tmp_143) => {
            (*__tmp_143) = __tmp_142;
            (*__tmp_143).clone()
        }
    });
    let mut d: u32 = (match (
        { 6_u32 },
        &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut saved_record_53))
            .ptr
            .offset((j) as isize)),
    ) {
        (__tmp_144, __tmp_145) => {
            (*__tmp_145) = __tmp_144;
            (*__tmp_145).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"scoped pointers %u %u %u %u %u\n".as_ptr() as *const libc::c_char,
            (a),
            (b),
            (c),
            (d),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_48))[(j) as usize]),
        )
    });
}
static mut saved_52: std::cell::LazyCell<[*mut u32; 1]> = std::cell::LazyCell::new(|| unsafe {
    [(*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_48)).as_mut_ptr()]
});
static mut saved_record_53: std::cell::LazyCell<PointerSelector> =
    std::cell::LazyCell::new(|| unsafe {
        PointerSelector {
            ptr: (*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_48)).as_mut_ptr(),
        }
    });
pub unsafe fn test_stable_containers_54() {
    let mut k: i32 = 1;
    let mut key: u8 = 3_u8;
    let mut buf: Vec<u8> = vec![10_u8; 2_usize];
    buf[(k as usize)] = ((buf[(k as usize)] as i32) ^ (key as i32)) as u8;
    let mut a: [u32; 2] = [10_u32, 20_u32];
    a[(k as usize)] = (a[(k as usize)]).wrapping_add((1_u32 as u32));
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"ab".as_ptr(),
        (0..).take_while(|&i| *c"ab".as_ptr().add(i) != 0).count() + 1,
    )
    .to_vec();
    s[(k as usize)] = ((s[(k as usize)] as i32) + 1) as libc::c_char;
    let mut owner: Counts_55 = Counts_55 {
        counts: Vec::from([10_u32, 20_u32]),
    };
    owner.counts[(k as usize)] = (owner.counts[(k as usize)]).wrapping_add((1_u32 as u32));
    let mut v: Vec<i32> = vec![10; 2_usize];
    let mut vector_values: Vec<u32> = vec![10_u32; 2_usize];
    let vr: *mut Vec<u32> = &mut vector_values;
    (&mut (*vr))[(k as usize)] = ((&mut (*vr))[(k as usize)]).wrapping_add((1_u32 as u32));
    let mut ps: Vec<Pair_56> = vec![(Pair_56 { u: 10_u32, f: 20 }); 2_usize];
    ps[(k as usize)].u = (ps[(k as usize)].u).wrapping_add((1_u32 as u32));
    let mut compound: i32 = ({
        v[(k as usize)] += 1;
        v[(k as usize)]
    });
    let mut simple: i32 = ({
        v[(k as usize)] = 2;
        v[(k as usize)]
    });
    let mut member: i32 = ({
        ps[(k as usize)].f = 4;
        ps[(k as usize)].f
    });
    let mut g: Vec<Vec<i32>> = vec![vec![10; 2_usize]; 2_usize];
    let mut nested: i32 = ({
        (*{
            let __idx = (k as usize);
            &mut g[(k as usize)][__idx]
        }) = 5;
        (*{
            let __idx = (k as usize);
            &mut g[(k as usize)][__idx]
        })
    });
    let mut row: [u32; 2] = [10_u32, 20_u32];
    let mut pointers: [*mut u32; 2] = [row.as_mut_ptr(), row.as_mut_ptr()];
    let mut rows: *mut *mut u32 = pointers.as_mut_ptr();
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut indirect: u32 = ({
        (*(*rows.offset((i) as isize)).offset((j) as isize)) = 3_u32;
        (*(*rows.offset((i) as isize)).offset((j) as isize))
    });
    (unsafe {
        libc::printf(
            c"containers %u %u %d %u %u %u %d %d %d %d %u\n".as_ptr() as *const libc::c_char,
            (buf[(k as usize)] as u32),
            (a[(k as usize)]),
            (s[(k as usize)] as i32),
            (owner.counts[(k as usize)]),
            ((&mut (*vr))[(k as usize)]),
            (ps[(k as usize)].u),
            (compound),
            (simple),
            (member),
            (nested),
            (indirect),
        )
    });
    let mut it: UnsafeRandomAccessIterator<i32> = v.begin();
    let mut iterator_value: u32 = ((match ({ 1_u32 }, &mut (*it.iter_deref())) {
        (__tmp_146, __tmp_147) => {
            (*__tmp_147) = (((*__tmp_147) as u32).wrapping_add((__tmp_146 as u32))) as i32;
            (*__tmp_147).clone()
        }
    }) as u32);
    let mut m: UnsafeMap<i32, (i32, u32)> = UnsafeMap::new();
    (*m.subscript(&k, || 0_u32)) = 10_u32;
    let mut mapped_value: u32 = (match ({ 1_u32 }, &mut (*m.subscript(&k, || 0_u32))) {
        (__tmp_148, __tmp_149) => {
            (*__tmp_149) = (((*__tmp_149) as u32).wrapping_add((__tmp_148 as u32))) as u32;
            (*__tmp_149).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"nonflat values %u %u\n".as_ptr() as *const libc::c_char,
            (iterator_value),
            (mapped_value),
        )
    });
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, MoveCtorUnsafe, MoveAssignUnsafe, Default)]
pub struct Counts_55 {
    pub counts: Vec<u32>,
}
impl Counts_55 {
    pub unsafe fn move_from(_a0: *mut Counts_55) -> Self {
        let mut this = Self {
            counts: std::mem::take(&mut (*_a0).counts),
        };
        this
    }
    pub unsafe fn move_assign(&mut self, _a0: *mut Counts_55) -> *mut Counts_55 {
        {
            self.counts = std::mem::take(&mut (*_a0).counts);
        };
        return &mut (*(self as *mut Counts_55));
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Pair_56 {
    pub u: u32,
    pub f: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_stable_containers_54() });
    (unsafe { test_scoped_pointer_selectors_51() });
    let mut a: [i32; 2] = [10, 20];
    let mut index: i32 = 1;
    let mut value: i32 = ({
        a[(index) as usize] = 99;
        a[(index) as usize]
    });
    (unsafe {
        libc::printf(
            c"stable index %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (index),
            (value),
            (a[(0) as usize]),
            (a[(1) as usize]),
        )
    });
    value = ({
        a[((index) - (1)) as usize] = 42;
        a[((index) - (1)) as usize]
    });
    (unsafe {
        libc::printf(
            c"stable arithmetic %d %d %d\n".as_ptr() as *const libc::c_char,
            (value),
            (a[(0) as usize]),
            (a[(1) as usize]),
        )
    });
    let mut selector: Index_57 = Index_57 { value: 1 };
    value = ({
        a[(selector.value) as usize] = 88;
        a[(selector.value) as usize]
    });
    let mut rows: [[i32; 2]; 2] = [[1, 2], [3, 4]];
    let mut row_value: i32 = ({
        rows[(index) as usize][(index) as usize] = 55;
        rows[(index) as usize][(index) as usize]
    });
    (unsafe {
        libc::printf(
            c"stable composite %d %d %d\n".as_ptr() as *const libc::c_char,
            (value),
            (a[(1) as usize]),
            (row_value),
        )
    });
    let alias: *mut i32 = &mut a[(0) as usize];
    (*alias) = 0;
    value = (match ({ 1 }, &mut (a[(*alias) as usize])) {
        (__tmp_150, __tmp_151) => {
            (*__tmp_151) = __tmp_150;
            (*__tmp_151).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"aliased index %d %d %d\n".as_ptr() as *const libc::c_char,
            (value),
            (a[(0) as usize]),
            (a[(1) as usize]),
        )
    });
    let mut pointer: *mut i32 = a.as_mut_ptr();
    let reference: *mut [i32; 2] = &mut a;
    value = ({
        (*pointer.offset((index) as isize)) = 66;
        (*pointer.offset((index) as isize))
    });
    let mut reference_value: i32 = ({
        (*reference)[(index) as usize] = 77;
        (*reference)[(index) as usize]
    });
    let mut deref_value: i32 = ({
        (*pointer) = 55;
        (*pointer)
    });
    (unsafe {
        libc::printf(
            c"stable indirect %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (value),
            (reference_value),
            (deref_value),
            (a[(0) as usize]),
            (a[(1) as usize]),
        )
    });
    let mut indices: [i32; 2] = [1, 0];
    value = ({
        (*pointer.offset((selector.value) as isize)) = 55;
        (*pointer.offset((selector.value) as isize))
    });
    reference_value = ({
        (*reference)[(indices[(0) as usize]) as usize] = 44;
        (*reference)[(indices[(0) as usize]) as usize]
    });
    deref_value = ({
        (*(pointer.offset((selector.value) as isize))) = 33;
        (*(pointer.offset((selector.value) as isize)))
    });
    (unsafe {
        libc::printf(
            c"aggregate selectors %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (value),
            (reference_value),
            (deref_value),
            (a[(1) as usize]),
        )
    });
    let mut owner: Owner_58 = Owner_58 {
        values: [0, 20],
        index: 0,
    };
    value = (match (
        { 1 },
        &mut (owner.values[(owner.values[(0) as usize]) as usize]),
    ) {
        (__tmp_152, __tmp_153) => {
            (*__tmp_153) = __tmp_152;
            (*__tmp_153).clone()
        }
    });
    reference_value = ({
        owner.values[(owner.index) as usize] = 11;
        owner.values[(owner.index) as usize]
    });
    (unsafe {
        libc::printf(
            c"owner selectors %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (value),
            (reference_value),
            (owner.values[(0) as usize]),
            (owner.values[(1) as usize]),
        )
    });
    let mut alias_selector: Index_57 = Index_57 { value: 0 };
    let mut member_alias: *mut i32 = (&mut alias_selector.value as *mut i32);
    value = (match (
        { 1 },
        &mut (*member_alias.offset((alias_selector.value) as isize)),
    ) {
        (__tmp_154, __tmp_155) => {
            (*__tmp_155) = __tmp_154;
            (*__tmp_155).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"member alias %d %d\n".as_ptr() as *const libc::c_char,
            (value),
            (alias_selector.value),
        )
    });
    let mut self_index: i32 = 0;
    let mut self_: *mut i32 = (&mut self_index as *mut i32);
    value = (match ({ 1 }, &mut (*self_.offset((self_index) as isize))) {
        (__tmp_156, __tmp_157) => {
            (*__tmp_157) = __tmp_156;
            (*__tmp_157).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"aliased indirect %d %d\n".as_ptr() as *const libc::c_char,
            (value),
            (self_index),
        )
    });
    let mut captured_index: i32 = 0;
    let mut captured_pointer: *mut i32 = (&mut captured_index as *mut i32);
    let mut assign_captured: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let captured_pointer: *mut *mut i32 = &mut captured_pointer;
            let captured_index: *mut i32 = &mut captured_index;
        },
        || -> i32 {
            return (match (
                { 10000 },
                &mut (*(*captured_pointer).offset((*captured_index) as isize)),
            ) {
                (__tmp_158, __tmp_159) => {
                    (*__tmp_159) = __tmp_158;
                    (*__tmp_159).clone()
                }
            });
        }
    );
    value = (unsafe { assign_captured.call() }).clone();
    (unsafe {
        libc::printf(
            c"captured indirect %d %d\n".as_ptr() as *const libc::c_char,
            (value),
            (captured_index),
        )
    });
    (unsafe { test_local_members_44() });
    (unsafe { test_global_members_45() });
    (unsafe { test_static_members_46() });
    (unsafe { test_reference_members_5() });
    (unsafe { test_reference_members_7() });
    (unsafe { test_reference_pointer_9() });
    (unsafe { test_reference_subfields_11() });
    (unsafe { test_reference_subfields_14() });
    (unsafe { test_captured_alias_17() });
    (unsafe { test_0() });
    (unsafe { test_1() });
    (unsafe { test_2() });
    (unsafe { test_comma_3() });
    (unsafe { test_comma_4() });
    let mut values: [u32; 2] = [10_u32, 20_u32];
    let ref_: *mut [u32; 2] = &mut values;
    let mut i: i32 = 0;
    let mut result: u32 = (match (
        { 5_u32 },
        &mut ((*({
            i.prefix_inc();
            (ref_).clone()
        }))[(0) as usize]),
    ) {
        (__tmp_160, __tmp_161) => {
            (*__tmp_161) = (((*__tmp_161) as u32).wrapping_add((__tmp_160 as u32))) as u32;
            (*__tmp_161).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"array reference %d %u %u\n".as_ptr() as *const libc::c_char,
            (i),
            (result),
            (values[(0) as usize]),
        )
    });
    (unsafe { test_borrows_25() });
    (unsafe { test_binding_31() });
    (unsafe { test_alias_scopes_36(10_i16) });
    (unsafe { test_boxed_array_37() });
    (unsafe { test_boxed_array_39() });
    let mut global_result: u32 = (match (
        { 1_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_array_41))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut global_array_41))[(0) as usize])
                as usize]),
    ) {
        (__tmp_162, __tmp_163) => {
            (*__tmp_163) = (((*__tmp_163) as u32).wrapping_add((__tmp_162 as u32))) as u32;
            (*__tmp_163).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"global array %u %u\n".as_ptr() as *const libc::c_char,
            (global_result),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_array_41))[(0) as usize]),
        )
    });
    i = 0;
    result = (match (
        { 1_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_rows_42))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut global_rows_42))
                [(i.postfix_inc()) as usize][(0) as usize]) as usize][(0) as usize]),
    ) {
        (__tmp_164, __tmp_165) => {
            (*__tmp_165) = (((*__tmp_165) as u32).wrapping_add((__tmp_164 as u32))) as u32;
            (*__tmp_165).clone()
        }
    });
    (unsafe {
        libc::printf(
            c"nested array %d %u %u %u\n".as_ptr() as *const libc::c_char,
            (i),
            (result),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_rows_42))[(0) as usize]
                [(0) as usize]),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_rows_42))[(1) as usize]
                [(0) as usize]),
        )
    });
    return 0;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Index_57 {
    pub value: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, Default)]
pub struct Owner_58 {
    pub values: [i32; 2],
    pub index: i32,
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_18);
    std::cell::LazyCell::force(&*&raw const global_record_21);
    std::cell::LazyCell::force(&*&raw const targets_23);
    std::cell::LazyCell::force(&*&raw const cursor_24);
    std::cell::LazyCell::force(&*&raw const selected_values_30);
    std::cell::LazyCell::force(&*&raw const initializer_target_33);
    std::cell::LazyCell::force(&*&raw const initializer_result_35);
    std::cell::LazyCell::force(&*&raw const global_array_41);
    std::cell::LazyCell::force(&*&raw const global_rows_42);
    std::cell::LazyCell::force(&*&raw const global_members_43);
    std::cell::LazyCell::force(&*&raw const scoped_values_48);
    std::cell::LazyCell::force(&*&raw const scoped_pointers_49);
    std::cell::LazyCell::force(&*&raw const scoped_record_50);
}
