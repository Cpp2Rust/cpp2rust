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
    let mut a: [u32; 3] = [10_u32, 20_u32, 30_u32];
    let mut i: i32 = 0;
    match ({ 5_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
        }
    };
    libc::printf(
        c"void %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ a[(0) as usize] } as i32),
        ({ a[(1) as usize] } as i32),
    );
    i = 0;
    let mut sum: u32 = {
        (match ({ 2_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_2, __tmp_3) => {
                (*__tmp_3) = (*__tmp_3).wrapping_add(__tmp_2);
                (*__tmp_3)
            }
        })
    };
    libc::printf(
        c"compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ sum } as i32),
        ({ a[(0) as usize] } as i32),
        ({ a[(1) as usize] } as i32),
    );
    i = 0;
    let mut assigned: u32 = {
        (match ({ 99_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_4, __tmp_5) => {
                (*__tmp_5) = __tmp_4;
                (*__tmp_5)
            }
        })
    };
    libc::printf(
        c"simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ assigned } as i32),
        ({ a[(0) as usize] } as i32),
        ({ a[(1) as usize] } as i32),
    );
    let mut plain: u32 = 10_u32;
    plain = (plain).wrapping_add(5_u32);
    let mut plain_result: u32 = {
        ({
            plain = (plain).wrapping_add(2_u32);
            plain
        })
    };
    libc::printf(
        c"plain %d %d\n".as_ptr() as *const libc::c_char,
        ({ plain_result } as i32),
        ({ plain } as i32),
    );
    i = 0;
    {
        let __tmp_6 = {
            i = 1;
            5_u32
        };
        a[({ i }) as usize] = a[({ i }) as usize].wrapping_add(__tmp_6)
    };
    libc::printf(
        c"rhs target %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ a[(0) as usize] } as i32),
        ({ a[(1) as usize] } as i32),
    );
    a[(0) as usize] = 0_u32;
    let mut selected: u32 = {
        (match ({ 1_u32 }, &mut (a[({ a[(0) as usize] }) as usize])) {
            (__tmp_7, __tmp_8) => {
                (*__tmp_8) = (*__tmp_8).wrapping_add(__tmp_7);
                (*__tmp_8)
            }
        })
    };
    libc::printf(
        c"self compound %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ selected } as i32),
        ({ a[(0) as usize] } as i32),
        ({ a[(1) as usize] } as i32),
    );
    a[(0) as usize] = 0_u32;
    selected = {
        (match ({ 1_u32 }, &mut (a[({ a[(0) as usize] }) as usize])) {
            (__tmp_9, __tmp_10) => {
                (*__tmp_10) = __tmp_9;
                (*__tmp_10)
            }
        })
    };
    libc::printf(
        c"self simple %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ selected } as i32),
        ({ a[(0) as usize] } as i32),
        ({ a[(1) as usize] } as i32),
    );
}
pub unsafe fn test_1() {
    let mut a: [i16; 3] = [10_i16, 20_i16, 30_i16];
    let mut i: i32 = 0;
    match ({ 5 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_11, __tmp_12) => {
            (*__tmp_12) = (((*__tmp_12) as i32) + __tmp_11) as i16;
        }
    };
    libc::printf(
        c"void %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ a[(0) as usize] } as i32),
        ({ a[(1) as usize] } as i32),
    );
    i = 0;
    let mut sum: i16 = {
        (match ({ 2 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_13, __tmp_14) => {
                (*__tmp_14) = (((*__tmp_14) as i32) + __tmp_13) as i16;
                (*__tmp_14)
            }
        })
    };
    libc::printf(
        c"compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ sum } as i32),
        ({ a[(0) as usize] } as i32),
        ({ a[(1) as usize] } as i32),
    );
    i = 0;
    let mut assigned: i16 = {
        (match ({ 99_i16 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_15, __tmp_16) => {
                (*__tmp_16) = __tmp_15;
                (*__tmp_16)
            }
        })
    };
    libc::printf(
        c"simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ assigned } as i32),
        ({ a[(0) as usize] } as i32),
        ({ a[(1) as usize] } as i32),
    );
    let mut plain: i16 = 10_i16;
    plain = ((plain as i32) + 5) as i16;
    let mut plain_result: i16 = {
        ({
            plain = ((plain as i32) + 2) as i16;
            plain
        })
    };
    libc::printf(
        c"plain %d %d\n".as_ptr() as *const libc::c_char,
        ({ plain_result } as i32),
        ({ plain } as i32),
    );
    i = 0;
    {
        let __tmp_17 = ({
            i = 1;
            5_i16
        } as i32);
        a[({ i }) as usize] = ((a[({ i }) as usize] as i32) + __tmp_17) as i16
    };
    libc::printf(
        c"rhs target %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ a[(0) as usize] } as i32),
        ({ a[(1) as usize] } as i32),
    );
    a[(0) as usize] = 0_i16;
    let mut selected: i16 = {
        (match ({ 1 }, &mut (a[({ a[(0) as usize] }) as usize])) {
            (__tmp_18, __tmp_19) => {
                (*__tmp_19) = (((*__tmp_19) as i32) + __tmp_18) as i16;
                (*__tmp_19)
            }
        })
    };
    libc::printf(
        c"self compound %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ selected } as i32),
        ({ a[(0) as usize] } as i32),
        ({ a[(1) as usize] } as i32),
    );
    a[(0) as usize] = 0_i16;
    selected = {
        (match ({ 1_i16 }, &mut (a[({ a[(0) as usize] }) as usize])) {
            (__tmp_20, __tmp_21) => {
                (*__tmp_21) = __tmp_20;
                (*__tmp_21)
            }
        })
    };
    libc::printf(
        c"self simple %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ selected } as i32),
        ({ a[(0) as usize] } as i32),
        ({ a[(1) as usize] } as i32),
    );
}
pub unsafe fn test_2() {
    let mut a: [i32; 3] = [10, 20, 30];
    let mut i: i32 = 0;
    a[(i.postfix_inc()) as usize] += 5;
    libc::printf(
        c"void %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ a[(0) as usize] }),
        ({ a[(1) as usize] }),
    );
    i = 0;
    let mut sum: i32 = {
        (match ({ 2 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_22, __tmp_23) => {
                (*__tmp_23) = (*__tmp_23) + __tmp_22;
                (*__tmp_23)
            }
        })
    };
    libc::printf(
        c"compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ sum }),
        ({ a[(0) as usize] }),
        ({ a[(1) as usize] }),
    );
    i = 0;
    let mut assigned: i32 = {
        (match ({ 99 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_24, __tmp_25) => {
                (*__tmp_25) = __tmp_24;
                (*__tmp_25)
            }
        })
    };
    libc::printf(
        c"simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ assigned }),
        ({ a[(0) as usize] }),
        ({ a[(1) as usize] }),
    );
    let mut plain: i32 = 10;
    plain += 5;
    let mut plain_result: i32 = {
        ({
            plain += 2;
            plain
        })
    };
    libc::printf(
        c"plain %d %d\n".as_ptr() as *const libc::c_char,
        ({ plain_result }),
        ({ plain }),
    );
    i = 0;
    a[({ i }) as usize] += {
        i = 1;
        5
    };
    libc::printf(
        c"rhs target %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ a[(0) as usize] }),
        ({ a[(1) as usize] }),
    );
    a[(0) as usize] = 0;
    let mut selected: i32 = {
        (match ({ 1 }, &mut (a[({ a[(0) as usize] }) as usize])) {
            (__tmp_26, __tmp_27) => {
                (*__tmp_27) = (*__tmp_27) + __tmp_26;
                (*__tmp_27)
            }
        })
    };
    libc::printf(
        c"self compound %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ selected }),
        ({ a[(0) as usize] }),
        ({ a[(1) as usize] }),
    );
    a[(0) as usize] = 0;
    selected = {
        (match ({ 1 }, &mut (a[({ a[(0) as usize] }) as usize])) {
            (__tmp_28, __tmp_29) => {
                (*__tmp_29) = __tmp_28;
                (*__tmp_29)
            }
        })
    };
    libc::printf(
        c"self simple %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ selected }),
        ({ a[(0) as usize] }),
        ({ a[(1) as usize] }),
    );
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
        (__tmp_30, __tmp_31) => {
            (*__tmp_31) = (*__tmp_31).wrapping_add(__tmp_30);
        }
    };
    libc::printf(
        c"direct void %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ x } as i32),
    );
    let mut result: u32 = {
        (match (
            { 2_u32 },
            &mut (*({
                i.prefix_inc();
                &mut x
            })),
        ) {
            (__tmp_32, __tmp_33) => {
                (*__tmp_33) = (*__tmp_33).wrapping_add(__tmp_32);
                (*__tmp_33)
            }
        })
    };
    libc::printf(
        c"direct compound %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result } as i32),
        ({ x } as i32),
    );
    result = {
        (match (
            { 99_u32 },
            &mut (*({
                i.prefix_inc();
                &mut x
            })),
        ) {
            (__tmp_34, __tmp_35) => {
                (*__tmp_35) = __tmp_34;
                (*__tmp_35)
            }
        })
    };
    libc::printf(
        c"direct simple %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result } as i32),
        ({ x } as i32),
    );
    let mut p: *mut u32 = (&mut x as *mut u32);
    match (
        { 5_u32 },
        &mut (*({
            i.prefix_inc();
            { p }
        })),
    ) {
        (__tmp_36, __tmp_37) => {
            (*__tmp_37) = (*__tmp_37).wrapping_add(__tmp_36);
        }
    };
    libc::printf(
        c"indirect void %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ (*{ p }) } as i32),
    );
    result = {
        (match (
            { 2_u32 },
            &mut (*({
                i.prefix_inc();
                { p }
            })),
        ) {
            (__tmp_38, __tmp_39) => {
                (*__tmp_39) = (*__tmp_39).wrapping_add(__tmp_38);
                (*__tmp_39)
            }
        })
    };
    libc::printf(
        c"indirect compound %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result } as i32),
        ({ (*{ p }) } as i32),
    );
    result = {
        (match (
            { 99_u32 },
            &mut (*({
                i.prefix_inc();
                { p }
            })),
        ) {
            (__tmp_40, __tmp_41) => {
                (*__tmp_41) = __tmp_40;
                (*__tmp_41)
            }
        })
    };
    libc::printf(
        c"indirect simple %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result } as i32),
        ({ (*{ p }) } as i32),
    );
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
        (__tmp_42, __tmp_43) => {
            (*__tmp_43) = (((*__tmp_43) as i32) + __tmp_42) as i16;
        }
    };
    libc::printf(
        c"direct void %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ x } as i32),
    );
    let mut result: i16 = {
        (match (
            { 2 },
            &mut (*({
                i.prefix_inc();
                &mut x
            })),
        ) {
            (__tmp_44, __tmp_45) => {
                (*__tmp_45) = (((*__tmp_45) as i32) + __tmp_44) as i16;
                (*__tmp_45)
            }
        })
    };
    libc::printf(
        c"direct compound %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result } as i32),
        ({ x } as i32),
    );
    result = {
        (match (
            { 99_i16 },
            &mut (*({
                i.prefix_inc();
                &mut x
            })),
        ) {
            (__tmp_46, __tmp_47) => {
                (*__tmp_47) = __tmp_46;
                (*__tmp_47)
            }
        })
    };
    libc::printf(
        c"direct simple %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result } as i32),
        ({ x } as i32),
    );
    let mut p: *mut i16 = (&mut x as *mut i16);
    match (
        { 5 },
        &mut (*({
            i.prefix_inc();
            { p }
        })),
    ) {
        (__tmp_48, __tmp_49) => {
            (*__tmp_49) = (((*__tmp_49) as i32) + __tmp_48) as i16;
        }
    };
    libc::printf(
        c"indirect void %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ (*{ p }) } as i32),
    );
    result = {
        (match (
            { 2 },
            &mut (*({
                i.prefix_inc();
                { p }
            })),
        ) {
            (__tmp_50, __tmp_51) => {
                (*__tmp_51) = (((*__tmp_51) as i32) + __tmp_50) as i16;
                (*__tmp_51)
            }
        })
    };
    libc::printf(
        c"indirect compound %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result } as i32),
        ({ (*{ p }) } as i32),
    );
    result = {
        (match (
            { 99_i16 },
            &mut (*({
                i.prefix_inc();
                { p }
            })),
        ) {
            (__tmp_52, __tmp_53) => {
                (*__tmp_53) = __tmp_52;
                (*__tmp_53)
            }
        })
    };
    libc::printf(
        c"indirect simple %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result } as i32),
        ({ (*{ p }) } as i32),
    );
}
pub unsafe fn test_reference_members_5() {
    let mut index: u32 = 0_u32;
    let mut other: u32 = 77_u32;
    let mut a: [Slot_6; 2] = [Slot_6 { value: &mut index }, Slot_6 { value: &mut other }];
    (*a[({ index }) as usize].value) = (*a[({ index }) as usize].value).wrapping_add(1_u32);
    libc::printf(
        c"reference void %d %d\n".as_ptr() as *const libc::c_char,
        ({ index } as i32),
        ({ other } as i32),
    );
    index = 0_u32;
    let mut result: u32 = {
        (match ({ 1_u32 }, &mut (*a[({ index }) as usize].value)) {
            (__tmp_54, __tmp_55) => {
                (*__tmp_55) = (*__tmp_55).wrapping_add(__tmp_54);
                (*__tmp_55)
            }
        })
    };
    libc::printf(
        c"reference compound %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index } as i32),
        ({ other } as i32),
        ({ result } as i32),
    );
    index = 0_u32;
    result = {
        (match ({ 1_u32 }, &mut (*a[({ index }) as usize].value)) {
            (__tmp_56, __tmp_57) => {
                (*__tmp_57) = __tmp_56;
                (*__tmp_57)
            }
        })
    };
    libc::printf(
        c"reference simple %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index } as i32),
        ({ other } as i32),
        ({ result } as i32),
    );
    index = 0_u32;
    result = {
        (match ({ 1_u32 }, &mut (*a[(index.postfix_inc()) as usize].value)) {
            (__tmp_58, __tmp_59) => {
                (*__tmp_59) = (*__tmp_59).wrapping_add(__tmp_58);
                (*__tmp_59)
            }
        })
    };
    libc::printf(
        c"reference effect %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index } as i32),
        ({ other } as i32),
        ({ result } as i32),
    );
    index = 0_u32;
    result = {
        (match (
            {
                {
                    index = 1_u32;
                    2_u32
                }
            },
            &mut (*a[({ index }) as usize].value),
        ) {
            (__tmp_60, __tmp_61) => {
                (*__tmp_61) = (*__tmp_61).wrapping_add(__tmp_60);
                (*__tmp_61)
            }
        })
    };
    libc::printf(
        c"reference rhs %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index } as i32),
        ({ other } as i32),
        ({ result } as i32),
    );
    index = 0_u32;
    (*a[({ index }) as usize].value) = 1_u32;
    libc::printf(
        c"reference void simple %d %d\n".as_ptr() as *const libc::c_char,
        ({ index } as i32),
        ({ other } as i32),
    );
}
pub unsafe fn test_reference_members_7() {
    let mut index: i16 = 0_i16;
    let mut other: i16 = 77_i16;
    let mut a: [Slot_8; 2] = [Slot_8 { value: &mut index }, Slot_8 { value: &mut other }];
    (*a[({ index }) as usize].value) = (((*a[({ index }) as usize].value) as i32) + 1) as i16;
    libc::printf(
        c"reference void %d %d\n".as_ptr() as *const libc::c_char,
        ({ index } as i32),
        ({ other } as i32),
    );
    index = 0_i16;
    let mut result: i16 = {
        (match ({ 1 }, &mut (*a[({ index }) as usize].value)) {
            (__tmp_62, __tmp_63) => {
                (*__tmp_63) = (((*__tmp_63) as i32) + __tmp_62) as i16;
                (*__tmp_63)
            }
        })
    };
    libc::printf(
        c"reference compound %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index } as i32),
        ({ other } as i32),
        ({ result } as i32),
    );
    index = 0_i16;
    result = {
        (match ({ 1_i16 }, &mut (*a[({ index }) as usize].value)) {
            (__tmp_64, __tmp_65) => {
                (*__tmp_65) = __tmp_64;
                (*__tmp_65)
            }
        })
    };
    libc::printf(
        c"reference simple %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index } as i32),
        ({ other } as i32),
        ({ result } as i32),
    );
    index = 0_i16;
    result = {
        (match ({ 1 }, &mut (*a[(index.postfix_inc()) as usize].value)) {
            (__tmp_66, __tmp_67) => {
                (*__tmp_67) = (((*__tmp_67) as i32) + __tmp_66) as i16;
                (*__tmp_67)
            }
        })
    };
    libc::printf(
        c"reference effect %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index } as i32),
        ({ other } as i32),
        ({ result } as i32),
    );
    index = 0_i16;
    result = {
        (match (
            {
                ({
                    index = 1_i16;
                    2_i16
                } as i32)
            },
            &mut (*a[({ index }) as usize].value),
        ) {
            (__tmp_68, __tmp_69) => {
                (*__tmp_69) = (((*__tmp_69) as i32) + __tmp_68) as i16;
                (*__tmp_69)
            }
        })
    };
    libc::printf(
        c"reference rhs %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index } as i32),
        ({ other } as i32),
        ({ result } as i32),
    );
    index = 0_i16;
    (*a[({ index }) as usize].value) = 1_i16;
    libc::printf(
        c"reference void simple %d %d\n".as_ptr() as *const libc::c_char,
        ({ index } as i32),
        ({ other } as i32),
    );
}
pub unsafe fn test_reference_members_9() {
    let mut index: i32 = 0;
    let mut other: i32 = 77;
    let mut a: [Slot_10; 2] = [Slot_10 { value: &mut index }, Slot_10 { value: &mut other }];
    (*a[({ index }) as usize].value) += 1;
    libc::printf(
        c"reference void %d %d\n".as_ptr() as *const libc::c_char,
        ({ index }),
        ({ other }),
    );
    index = 0;
    let mut result: i32 = {
        (match ({ 1 }, &mut (*a[({ index }) as usize].value)) {
            (__tmp_70, __tmp_71) => {
                (*__tmp_71) = (*__tmp_71) + __tmp_70;
                (*__tmp_71)
            }
        })
    };
    libc::printf(
        c"reference compound %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index }),
        ({ other }),
        ({ result }),
    );
    index = 0;
    result = {
        (match ({ 1 }, &mut (*a[({ index }) as usize].value)) {
            (__tmp_72, __tmp_73) => {
                (*__tmp_73) = __tmp_72;
                (*__tmp_73)
            }
        })
    };
    libc::printf(
        c"reference simple %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index }),
        ({ other }),
        ({ result }),
    );
    index = 0;
    result = {
        (match ({ 1 }, &mut (*a[(index.postfix_inc()) as usize].value)) {
            (__tmp_74, __tmp_75) => {
                (*__tmp_75) = (*__tmp_75) + __tmp_74;
                (*__tmp_75)
            }
        })
    };
    libc::printf(
        c"reference effect %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index }),
        ({ other }),
        ({ result }),
    );
    index = 0;
    result = {
        (match (
            {
                {
                    index = 1;
                    2
                }
            },
            &mut (*a[({ index }) as usize].value),
        ) {
            (__tmp_76, __tmp_77) => {
                (*__tmp_77) = (*__tmp_77) + __tmp_76;
                (*__tmp_77)
            }
        })
    };
    libc::printf(
        c"reference rhs %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index }),
        ({ other }),
        ({ result }),
    );
    index = 0;
    (*a[({ index }) as usize].value) = 1;
    libc::printf(
        c"reference void simple %d %d\n".as_ptr() as *const libc::c_char,
        ({ index }),
        ({ other }),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Slot_6 {
    pub value: *mut u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Slot_8 {
    pub value: *mut i16,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Slot_10 {
    pub value: *mut i32,
}
pub unsafe fn test_pointer_elements_11() {
    let mut index: i32 = 0;
    let mut ptrs: [*mut i32; 2] = [(&mut index as *mut i32), (&mut index as *mut i32)];
    (*{ ptrs[({ index }) as usize] }) = 1;
    (*{ ptrs[({ index }) as usize] }) -= 1;
    let mut result: i32 = {
        (match ({ 1 }, &mut (*{ ptrs[({ index }) as usize] })) {
            (__tmp_78, __tmp_79) => {
                (*__tmp_79) = __tmp_78;
                (*__tmp_79)
            }
        })
    };
    libc::printf(
        c"pointer elements %d %d\n".as_ptr() as *const libc::c_char,
        ({ index }),
        ({ result }),
    );
    let mut self_: *mut i32 = (&mut index as *mut i32);
    (*{ self_ }.offset((({ index }) - (1)) as isize)) = 0;
    (*{ self_ }.offset(({ index }) as isize)) += 2;
    let mut holder: Holder_12 = Holder_12 {
        p: (&mut index as *mut i32),
    };
    let mut h: *mut Holder_12 = (&mut holder as *mut Holder_12);
    (*{ (*{ h }).p }.offset((({ index }) - (2)) as isize)) = 3;
    libc::printf(
        c"pointer offsets %d\n".as_ptr() as *const libc::c_char,
        ({ index }),
    );
    (*{ ptrs[(({ index }) - (3)) as usize] }).prefix_inc();
    (*{ ptrs[(({ index }) - (4)) as usize] }).postfix_inc();
    (*{ self_ }.offset((({ index }) - (5)) as isize)).postfix_dec();
    let mut value: i32 = { (*(*{ self_ }.offset((({ index }) - (4)) as isize)).prefix_inc()) };
    libc::printf(
        c"pointer increments %d %d\n".as_ptr() as *const libc::c_char,
        ({ index }),
        ({ value }),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder_12 {
    pub p: *mut i32,
}
pub unsafe fn test_reference_pointer_13() {
    let mut p: *mut Node_14 = std::ptr::null_mut();
    let mut q: *mut Node_14 = std::ptr::null_mut();
    let mut first: Node_14 = Node_14 { link: &mut p };
    let mut second: Node_14 = Node_14 { link: &mut q };
    p = (&mut first as *mut Node_14);
    q = (&mut first as *mut Node_14);
    let mut result: *mut Node_14 = {
        (match ({ (&mut second as *mut Node_14) }, &mut (*(*{ p }).link)) {
            (__tmp_80, __tmp_81) => {
                (*__tmp_81) = __tmp_80;
                (*__tmp_81)
            }
        })
    };
    libc::printf(
        c"reference pointer %d %d\n".as_ptr() as *const libc::c_char,
        ((({ p }) == (&mut second as *mut Node_14)) as i32),
        ((({ result }) == (&mut second as *mut Node_14)) as i32),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Node_14 {
    pub link: *mut *mut Node_14,
}
pub unsafe fn test_reference_subfields_15() {
    let mut index: Index_16 = Index_16 { value: 0_u32 };
    let mut other: Index_16 = Index_16 { value: 77_u32 };
    let mut a: [Slot_17; 2] = [Slot_17 { ref_: &mut index }, Slot_17 { ref_: &mut other }];
    let mut result: u32 = {
        (match (
            { 1_u32 },
            &mut ((*a[({ index.value }) as usize].ref_).value),
        ) {
            (__tmp_82, __tmp_83) => {
                (*__tmp_83) = (*__tmp_83).wrapping_add(__tmp_82);
                (*__tmp_83)
            }
        })
    };
    libc::printf(
        c"reference subfield compound %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ result } as i32),
        ({ index.value } as i32),
        ({ other.value } as i32),
    );
    index.value = 0_u32;
    result = {
        (match (
            { 1_u32 },
            &mut ((*a[({ index.value }) as usize].ref_).value),
        ) {
            (__tmp_84, __tmp_85) => {
                (*__tmp_85) = __tmp_84;
                (*__tmp_85)
            }
        })
    };
    libc::printf(
        c"reference subfield simple %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ result } as i32),
        ({ index.value } as i32),
        ({ other.value } as i32),
    );
}
pub unsafe fn test_reference_subfields_18() {
    let mut index: Index_19 = Index_19 { value: 0_i16 };
    let mut other: Index_19 = Index_19 { value: 77_i16 };
    let mut a: [Slot_20; 2] = [Slot_20 { ref_: &mut index }, Slot_20 { ref_: &mut other }];
    let mut result: i16 = {
        (match ({ 1 }, &mut ((*a[({ index.value }) as usize].ref_).value)) {
            (__tmp_86, __tmp_87) => {
                (*__tmp_87) = (((*__tmp_87) as i32) + __tmp_86) as i16;
                (*__tmp_87)
            }
        })
    };
    libc::printf(
        c"reference subfield compound %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ result } as i32),
        ({ index.value } as i32),
        ({ other.value } as i32),
    );
    index.value = 0_i16;
    result = {
        (match (
            { 1_i16 },
            &mut ((*a[({ index.value }) as usize].ref_).value),
        ) {
            (__tmp_88, __tmp_89) => {
                (*__tmp_89) = __tmp_88;
                (*__tmp_89)
            }
        })
    };
    libc::printf(
        c"reference subfield simple %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ result } as i32),
        ({ index.value } as i32),
        ({ other.value } as i32),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Index_16 {
    pub value: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Slot_17 {
    pub ref_: *mut Index_16,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Index_19 {
    pub value: i16,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Slot_20 {
    pub ref_: *mut Index_19,
}
pub unsafe fn test_captured_alias_21() {
    let mut x: i16 = 10_i16;
    let mut p: *mut i16 = (&mut x as *mut i16);
    let mut f: FnPtr<fn() -> i16> = lambda!(
        {
            let x: *mut i16 = &mut x;
            let p: *mut *mut i16 = &mut p;
        },
        || -> i16 {
            return {
                ({
                    let __tmp_90 = {
                        (*{ (*p) }) = (-1_i32 as i16);
                        0.5_f64
                    };
                    (*x) = (((*x) as f64) + __tmp_90) as i16;
                    (*x)
                })
            };
        }
    );
    let mut result: i32 = (f.call() as i32);
    libc::printf(
        c"captured outer alias %d %d\n".as_ptr() as *const libc::c_char,
        ({ result }),
        ({ x } as i32),
    );
}
pub static mut global_22: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 10 });
pub unsafe fn observe_global_23(mut assigned: i32) -> i32 {
    return (({ assigned }) + ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut global_22)) }));
}
pub unsafe fn observe_24(mut assigned: i32, mut stored: *const i32) -> i32 {
    return (({ assigned }) + ({ (*{ stored }) }));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct GlobalRecord_Inner {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct GlobalRecord {
    pub inner: GlobalRecord_Inner,
}
pub static mut global_record_25: std::cell::LazyCell<GlobalRecord> =
    std::cell::LazyCell::new(|| unsafe {
        GlobalRecord {
            inner: GlobalRecord_Inner { value: 10 },
        }
    });
pub unsafe fn observe_record_26(mut assigned: i32) -> i32 {
    return (({ assigned })
        + ({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_record_25))
                .inner
                .value
        }));
}
pub static mut targets_27: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [10, 20] });
pub static mut cursor_28: std::cell::LazyCell<*mut i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut targets_27)).as_mut_ptr()
});
pub unsafe fn test_borrows_29() {
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (observe_global_23({
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_22)) = 99;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_22))
            }
        })),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (observe_global_23({
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_22)) += 5;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_22))
            }
        })),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (observe_global_23({
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_22)) = observe_24(
                    0,
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_22))
                        as *mut i32)
                        .cast_const(),
                );
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_22))
            }
        })),
    );
    let mut assigned: i32 = ({
        ({
            let __tmp_91 = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_30)) = (-1_i32 as i16);
                0.5_f64
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_30)) =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_30)) as f64) + __tmp_91)
                    as i16;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_30))
        })
    } as i32);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ({ assigned }),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_30)) } as i32),
    );
    let mut aliased: i16 = 10_i16;
    let mut alias: *mut i16 = (&mut aliased as *mut i16);
    assigned = ({
        ({
            let __tmp_92 = {
                (*{ alias }) = (-1_i32 as i16);
                0.5_f64
            };
            aliased = ((aliased as f64) + __tmp_92) as i16;
            aliased
        })
    } as i32);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ({ assigned }),
        ({ aliased } as i32),
    );
    let mut enabled: bool = {
        ({
            let __tmp_93 = {
                observe_24(
                    0,
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_22))
                        as *mut i32)
                        .cast_const(),
                );
                0.5_f64
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_31)) =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut flag_31)) as u8 as f64)
                    + __tmp_93)
                    != 0.0;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_31))
        })
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ({ enabled } as i32),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_31)) } as i32),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (observe_record_26({
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_record_25))
                    .inner
                    .value = 99;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_record_25))
                    .inner
                    .value
            }
        })),
    );
    let mut shifted: *mut i32 = {
        ({
            let __tmp_94 = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_28)) =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut targets_27))
                        .as_mut_ptr()
                        .offset((1) as isize);
                1
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_28)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_28))
                    .offset(-(__tmp_94 as isize));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_28))
        })
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((({ (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_28)) })
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut targets_27)).as_mut_ptr()))
            as i32),
        ((({ shifted }) == ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_28)) }))
            as i32),
    );
    let mut local: i32 = 10;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _assigned: i32 = {
                {
                    local = 99;
                    local
                }
            };
            let _stored: *const i32 = (&mut local as *mut i32).cast_const();
            observe_24(_assigned, _stored)
        }),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _assigned: i32 = {
                {
                    local += 5;
                    local
                }
            };
            let _stored: *const i32 = (&mut local as *mut i32).cast_const();
            observe_24(_assigned, _stored)
        }),
    );
    let mut record: Record_32 = Record_32 { value: 10 };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _assigned: i32 = {
                {
                    record.value = 99;
                    record.value
                }
            };
            let _stored: *const i32 = (&mut record.value as *mut i32).cast_const();
            observe_24(_assigned, _stored)
        }),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _assigned: i32 = {
                {
                    record.value += 5;
                    record.value
                }
            };
            let _stored: *const i32 = (&mut record.value as *mut i32).cast_const();
            observe_24(_assigned, _stored)
        }),
    );
    let mut first: Link_33 = <Link_33>::default();
    first = Link_33 {
        next: (&mut first as *mut Link_33),
    };
    let mut second: Link_33 = Link_33 {
        next: (&mut first as *mut Link_33),
    };
    let selector: *mut *mut Link_33 = &mut first.next;
    let mut selected: *mut Link_33 = {
        (match (
            { (&mut second as *mut Link_33) },
            &mut ((*{ (*selector) }).next),
        ) {
            (__tmp_95, __tmp_96) => {
                (*__tmp_96) = __tmp_95;
                (*__tmp_96)
            }
        })
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((({ selected }) == (&mut second as *mut Link_33)) as i32),
        ((({ first.next }) == (&mut second as *mut Link_33)) as i32),
    );
    object!(values, CxxVector<i32>, |values| Constructor::constructor(
        (values),
        (1_usize, (&mut (10)).bind_lvalue_const())
    ));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _assigned: i32 = {
                match (
                    { 99 },
                    &mut (*CxxVector::element((&mut values).bind_lvalue(), 0_usize)),
                ) {
                    (__tmp_97, __tmp_98) => {
                        (*__tmp_98) = __tmp_97;
                        (*__tmp_98)
                    }
                }
            };
            let _stored: *const i32 =
                (&mut (*CxxVector::element((&mut values).bind_lvalue(), 0_usize)) as *mut i32)
                    .cast_const();
            observe_24(_assigned, _stored)
        }),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _assigned: i32 = {
                match (
                    { 5 },
                    &mut (*CxxVector::element((&mut values).bind_lvalue(), 0_usize)),
                ) {
                    (__tmp_99, __tmp_100) => {
                        (*__tmp_100) = (*__tmp_100) + __tmp_99;
                        (*__tmp_100)
                    }
                }
            };
            let _stored: *const i32 =
                (&mut (*CxxVector::element((&mut values).bind_lvalue(), 0_usize)) as *mut i32)
                    .cast_const();
            observe_24(_assigned, _stored)
        }),
    );
}
static mut promoted_30: std::cell::LazyCell<i16> = std::cell::LazyCell::new(|| unsafe { 10_i16 });
static mut flag_31: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Record_32 {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Link_33 {
    pub next: *mut Link_33,
}
pub static mut selected_values_34: std::cell::LazyCell<[u32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32, 20_u32, 30_u32] });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct IndexedBinding {}
impl IndexedBinding {
    pub unsafe fn get_1_0(this: *mut Self) -> *mut u32 {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut selected_values_34))[({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut selected_values_34))[(0) as usize]
        })
            as usize];
    }
}
pub unsafe fn test_binding_35() {
    let mut owner: IndexedBinding = <IndexedBinding>::default();
    let __decomp_36: *mut IndexedBinding = &mut owner;
    let value: *mut u32 = IndexedBinding::get_1_0(&raw mut (*__decomp_36));
    let mut result: u32 = {
        (match (
            { 1_u32 },
            &mut (*IndexedBinding::get_1_0(&raw mut (*__decomp_36))),
        ) {
            (__tmp_101, __tmp_102) => {
                (*__tmp_102) = (*__tmp_102).wrapping_add(__tmp_101);
                (*__tmp_102)
            }
        })
    };
    libc::printf(
        c"binding compound %u %u\n".as_ptr() as *const libc::c_char,
        ({ result }),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut selected_values_34))[(0) as usize] }),
    );
}
pub static mut initializer_target_37: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 10_u32 });
pub unsafe fn mutate_initializer_38() -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_37)) = 20_u32;
    return 1_u32;
}
pub static mut initializer_result_39: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe {
        {
            ({
                let __tmp_103 = mutate_initializer_38();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_37)) =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_37))
                        .wrapping_add(__tmp_103);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_37))
            })
        }
    });
pub unsafe fn test_alias_scopes_40(mut parameter: i16) {
    let mut p: *mut i16 = (&mut parameter as *mut i16);
    let mut result: i16 = {
        ({
            let __tmp_104 = {
                (*{ p }) = (-1_i32 as i16);
                0.5_f64
            };
            parameter = ((parameter as f64) + __tmp_104) as i16;
            parameter
        })
    };
    libc::printf(
        c"parameter %d %d\n".as_ptr() as *const libc::c_char,
        ({ result } as i32),
        ({ parameter } as i32),
    );
    let mut local: i16 = 10_i16;
    let mut mutate: FnPtr<fn() -> f64> = lambda!(
        {
            let local: *mut i16 = &mut local;
        },
        || -> f64 {
            (*local) = (-1_i32 as i16);
            return 0.5_f64;
        }
    );
    result = {
        ({
            let __tmp_105 = (mutate.call()).clone();
            local = ((local as f64) + __tmp_105) as i16;
            local
        })
    };
    libc::printf(
        c"capture %d %d\n".as_ptr() as *const libc::c_char,
        ({ result } as i32),
        ({ local } as i32),
    );
    libc::printf(
        c"initializer %u %u\n".as_ptr() as *const libc::c_char,
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_result_39)) }),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_37)) }),
    );
}
pub unsafe fn test_boxed_array_41() {
    let mut a: [u32; 3] = [0_u32, 20_u32, 30_u32];
    let mut p: *mut u32 = a.as_mut_ptr();
    let mut i: i32 = 0;
    let mut result: u32 = {
        (match (
            { 1_u32 },
            &mut (a[({ a[(i.postfix_inc()) as usize] }) as usize]),
        ) {
            (__tmp_106, __tmp_107) => {
                (*__tmp_107) = (*__tmp_107).wrapping_add(__tmp_106);
                (*__tmp_107)
            }
        })
    };
    libc::printf(
        c"boxed compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result } as i32),
        ({ a[(0) as usize] } as i32),
        ({ (*{ p }) } as i32),
    );
    a[(0) as usize] = 0_u32;
    i = 0;
    result = {
        (match (
            { 1_u32 },
            &mut (a[({ a[(i.postfix_inc()) as usize] }) as usize]),
        ) {
            (__tmp_108, __tmp_109) => {
                (*__tmp_109) = __tmp_108;
                (*__tmp_109)
            }
        })
    };
    libc::printf(
        c"boxed simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result } as i32),
        ({ a[(0) as usize] } as i32),
        ({ (*{ p }) } as i32),
    );
    result = {
        (match (
            { 1_u32 },
            &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_42))[({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut saved_42))[(0) as usize]
            })
                as usize]),
        ) {
            (__tmp_110, __tmp_111) => {
                (*__tmp_111) = (*__tmp_111).wrapping_add(__tmp_110);
                (*__tmp_111)
            }
        })
    };
    libc::printf(
        c"static array %d %d\n".as_ptr() as *const libc::c_char,
        ({ result } as i32),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut saved_42))[(0) as usize] } as i32),
    );
}
pub unsafe fn test_boxed_array_43() {
    let mut a: [i16; 3] = [0_i16, 20_i16, 30_i16];
    let mut p: *mut i16 = a.as_mut_ptr();
    let mut i: i32 = 0;
    let mut result: i16 = {
        (match (
            { 1 },
            &mut (a[({ a[(i.postfix_inc()) as usize] }) as usize]),
        ) {
            (__tmp_112, __tmp_113) => {
                (*__tmp_113) = (((*__tmp_113) as i32) + __tmp_112) as i16;
                (*__tmp_113)
            }
        })
    };
    libc::printf(
        c"boxed compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result } as i32),
        ({ a[(0) as usize] } as i32),
        ({ (*{ p }) } as i32),
    );
    a[(0) as usize] = 0_i16;
    i = 0;
    result = {
        (match (
            { 1_i16 },
            &mut (a[({ a[(i.postfix_inc()) as usize] }) as usize]),
        ) {
            (__tmp_114, __tmp_115) => {
                (*__tmp_115) = __tmp_114;
                (*__tmp_115)
            }
        })
    };
    libc::printf(
        c"boxed simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result } as i32),
        ({ a[(0) as usize] } as i32),
        ({ (*{ p }) } as i32),
    );
    result = {
        (match (
            { 1 },
            &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_44))[({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut saved_44))[(0) as usize]
            })
                as usize]),
        ) {
            (__tmp_116, __tmp_117) => {
                (*__tmp_117) = (((*__tmp_117) as i32) + __tmp_116) as i16;
                (*__tmp_117)
            }
        })
    };
    libc::printf(
        c"static array %d %d\n".as_ptr() as *const libc::c_char,
        ({ result } as i32),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut saved_44))[(0) as usize] } as i32),
    );
}
static mut saved_42: std::cell::LazyCell<[u32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32, 20_u32, 30_u32] });
static mut saved_44: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 20_i16, 30_i16] });
pub static mut global_array_45: std::cell::LazyCell<[u32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32, 20_u32, 30_u32] });
pub static mut global_rows_46: std::cell::LazyCell<[[u32; 2]; 2]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u32, 10_u32], [20_u32, 30_u32]] });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct IndexedMember {
    pub key: i32,
    pub value: u32,
    pub promoted: i16,
}
pub static mut global_members_47: std::cell::LazyCell<[IndexedMember; 2]> =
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
pub unsafe fn test_local_members_48() {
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
    let mut result: u32 = {
        (match (
            { 1_u32 },
            &mut (a[({ a[(i.postfix_inc()) as usize].key }) as usize].value),
        ) {
            (__tmp_118, __tmp_119) => {
                (*__tmp_119) = (*__tmp_119).wrapping_add(__tmp_118);
                (*__tmp_119)
            }
        })
    };
    libc::printf(
        c"member unsigned %d %u %u %u\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result }),
        ({ a[(0) as usize].value }),
        ({ a[(1) as usize].value }),
    );
    i = 0;
    match (
        { 1 },
        &mut (a[({ a[(i.postfix_inc()) as usize].key }) as usize].promoted),
    ) {
        (__tmp_120, __tmp_121) => {
            (*__tmp_121) = (((*__tmp_121) as i32) + __tmp_120) as i16;
        }
    };
    libc::printf(
        c"member promoted %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ a[(0) as usize].promoted } as i32),
        ({ a[(1) as usize].promoted } as i32),
    );
    i = 0;
    result = {
        (match (
            { 99_u32 },
            &mut (a[({ a[(i.postfix_inc()) as usize].key }) as usize].value),
        ) {
            (__tmp_122, __tmp_123) => {
                (*__tmp_123) = __tmp_122;
                (*__tmp_123)
            }
        })
    };
    libc::printf(
        c"member simple %d %u %u %u\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result }),
        ({ a[(0) as usize].value }),
        ({ a[(1) as usize].value }),
    );
    libc::printf(
        c"member alias %u\n".as_ptr() as *const libc::c_char,
        ({ (*{ p }).value }),
    );
}
pub unsafe fn test_global_members_49() {
    let mut i: i32 = 0;
    let mut result: u32 = {
        (match (
            { 1_u32 },
            &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_47))[({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_47))
                    [(i.postfix_inc()) as usize]
                    .key
            })
                as usize]
                .value),
        ) {
            (__tmp_124, __tmp_125) => {
                (*__tmp_125) = (*__tmp_125).wrapping_add(__tmp_124);
                (*__tmp_125)
            }
        })
    };
    libc::printf(
        c"member unsigned %d %u %u %u\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result }),
        ({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_47))[(0) as usize].value
        }),
        ({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_47))[(1) as usize].value
        }),
    );
    i = 0;
    match (
        { 1 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_47))[({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_47))
                [(i.postfix_inc()) as usize]
                .key
        })
            as usize]
            .promoted),
    ) {
        (__tmp_126, __tmp_127) => {
            (*__tmp_127) = (((*__tmp_127) as i32) + __tmp_126) as i16;
        }
    };
    libc::printf(
        c"member promoted %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_47))[(0) as usize]
                .promoted
        } as i32),
        ({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_47))[(1) as usize]
                .promoted
        } as i32),
    );
    i = 0;
    result = {
        (match (
            { 99_u32 },
            &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_47))[({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_47))
                    [(i.postfix_inc()) as usize]
                    .key
            })
                as usize]
                .value),
        ) {
            (__tmp_128, __tmp_129) => {
                (*__tmp_129) = __tmp_128;
                (*__tmp_129)
            }
        })
    };
    libc::printf(
        c"member simple %d %u %u %u\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result }),
        ({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_47))[(0) as usize].value
        }),
        ({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_47))[(1) as usize].value
        }),
    );
}
pub unsafe fn test_static_members_50() {
    let mut i: i32 = 0;
    let mut result: u32 = {
        (match (
            { 1_u32 },
            &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_51))[({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut a_51))[(i.postfix_inc()) as usize]
                    .key
            }) as usize]
                .value),
        ) {
            (__tmp_130, __tmp_131) => {
                (*__tmp_131) = (*__tmp_131).wrapping_add(__tmp_130);
                (*__tmp_131)
            }
        })
    };
    libc::printf(
        c"member unsigned %d %u %u %u\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result }),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut a_51))[(0) as usize].value }),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut a_51))[(1) as usize].value }),
    );
    i = 0;
    match (
        { 1 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_51))[({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut a_51))[(i.postfix_inc()) as usize].key
        }) as usize]
            .promoted),
    ) {
        (__tmp_132, __tmp_133) => {
            (*__tmp_133) = (((*__tmp_133) as i32) + __tmp_132) as i16;
        }
    };
    libc::printf(
        c"member promoted %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut a_51))[(0) as usize].promoted } as i32),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut a_51))[(1) as usize].promoted } as i32),
    );
    i = 0;
    result = {
        (match (
            { 99_u32 },
            &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_51))[({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut a_51))[(i.postfix_inc()) as usize]
                    .key
            }) as usize]
                .value),
        ) {
            (__tmp_134, __tmp_135) => {
                (*__tmp_135) = __tmp_134;
                (*__tmp_135)
            }
        })
    };
    libc::printf(
        c"member simple %d %u %u %u\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result }),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut a_51))[(0) as usize].value }),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut a_51))[(1) as usize].value }),
    );
}
static mut a_51: std::cell::LazyCell<[IndexedMember; 2]> = std::cell::LazyCell::new(|| unsafe {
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
pub static mut scoped_values_52: std::cell::LazyCell<[u32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [10_u32, 20_u32] });
pub static mut scoped_pointers_53: std::cell::LazyCell<[*mut u32; 1]> =
    std::cell::LazyCell::new(|| unsafe {
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_52)).as_mut_ptr()]
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct PointerSelector {
    pub ptr: *mut u32,
}
pub static mut scoped_record_54: std::cell::LazyCell<PointerSelector> =
    std::cell::LazyCell::new(|| unsafe {
        PointerSelector {
            ptr: (*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_52)).as_mut_ptr(),
        }
    });
pub unsafe fn test_scoped_pointer_selectors_55() {
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut a: u32 = {
        ({
            (*{
                (*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_pointers_53))
                    [({ i }) as usize]
            }
            .offset(({ j }) as isize)) = 3_u32;
            (*{
                (*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_pointers_53))
                    [({ i }) as usize]
            }
            .offset(({ j }) as isize))
        })
    };
    let mut b: u32 = {
        ({
            (*{ (*std::cell::LazyCell::force_mut(&mut *&raw mut saved_56))[({ i }) as usize] }
                .offset(({ j }) as isize)) = 4_u32;
            (*{ (*std::cell::LazyCell::force_mut(&mut *&raw mut saved_56))[({ i }) as usize] }
                .offset(({ j }) as isize))
        })
    };
    let mut c: u32 = {
        ({
            (*{ (*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_record_54)).ptr }
                .offset(({ j }) as isize)) = 5_u32;
            (*{ (*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_record_54)).ptr }
                .offset(({ j }) as isize))
        })
    };
    let mut d: u32 = {
        ({
            (*{ (*std::cell::LazyCell::force_mut(&mut *&raw mut saved_record_57)).ptr }
                .offset(({ j }) as isize)) = 6_u32;
            (*{ (*std::cell::LazyCell::force_mut(&mut *&raw mut saved_record_57)).ptr }
                .offset(({ j }) as isize))
        })
    };
    libc::printf(
        c"scoped pointers %u %u %u %u %u\n".as_ptr() as *const libc::c_char,
        ({ a }),
        ({ b }),
        ({ c }),
        ({ d }),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_52))[({ j }) as usize] }),
    );
}
static mut saved_56: std::cell::LazyCell<[*mut u32; 1]> = std::cell::LazyCell::new(|| unsafe {
    [(*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_52)).as_mut_ptr()]
});
static mut saved_record_57: std::cell::LazyCell<PointerSelector> =
    std::cell::LazyCell::new(|| unsafe {
        PointerSelector {
            ptr: (*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_52)).as_mut_ptr(),
        }
    });
pub unsafe fn test_stable_containers_58() {
    let mut k: i32 = 1;
    let mut key: u8 = 3_u8;
    object!(buf, CxxVector<u8>, |buf| Constructor::constructor(
        (buf),
        (2_usize, (&mut (10_u8)).bind_lvalue_const())
    ));
    match (
        { ({ key } as i32) },
        &mut (*CxxVector::element((&mut buf).bind_lvalue(), ({ k } as usize))),
    ) {
        (__tmp_136, __tmp_137) => {
            (*__tmp_137) = (((*__tmp_137) as i32) ^ __tmp_136) as u8;
        }
    };
    let mut a: [u32; 2] = [10_u32, 20_u32];
    a[({ k } as usize)] = (a[({ k } as usize)]).wrapping_add((1_u32 as u32));
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"ab".as_ptr(),
        (0..).take_while(|&i| *c"ab".as_ptr().add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_s = std::mem::DropGuard::new(&raw mut s, |__p| unsafe { Destructible::destroy(__p) });
    s[({ k } as usize)] = ((s[({ k } as usize)] as i32) + 1) as libc::c_char;
    object!(owner, Counts_59, |owner| {
        Constructor::constructor(
            (&raw mut (*owner).counts),
            (
                (&mut (CxxInitializerList::new((&mut ([10_u32, 20_u32]) as *const u32), 2)))
                    .bind_parameter_object(),
            ),
        );
    });
    match (
        { 1_u32 },
        &mut (*CxxVector::element((&mut owner.counts).bind_lvalue(), ({ k } as usize))),
    ) {
        (__tmp_138, __tmp_139) => {
            (*__tmp_139) = (*__tmp_139).wrapping_add(__tmp_138);
        }
    };
    object!(v, CxxVector<i32>, |v| Constructor::constructor(
        (v),
        (2_usize, (&mut (10)).bind_lvalue_const())
    ));
    object!(vector_values, CxxVector<u32>, |vector_values| {
        Constructor::constructor(
            (vector_values),
            (2_usize, (&mut (10_u32)).bind_lvalue_const()),
        )
    });
    let vr: *mut CxxVector<u32> = &mut vector_values;
    match (
        { 1_u32 },
        &mut (*CxxVector::element(({ vr }).bind_lvalue(), ({ k } as usize))),
    ) {
        (__tmp_140, __tmp_141) => {
            (*__tmp_141) = (*__tmp_141).wrapping_add(__tmp_140);
        }
    };
    object!(ps, CxxVector<Pair_60>, |ps| Constructor::constructor(
        (ps),
        (
            2_usize,
            (&mut (Pair_60 { u: 10_u32, f: 20 })).bind_lvalue_const()
        )
    ));
    match (
        { 1_u32 },
        &mut ((*CxxVector::element((&mut ps).bind_lvalue(), ({ k } as usize))).u),
    ) {
        (__tmp_142, __tmp_143) => {
            (*__tmp_143) = (*__tmp_143).wrapping_add(__tmp_142);
        }
    };
    let mut compound: i32 = {
        (match (
            { 1 },
            &mut (*CxxVector::element((&mut v).bind_lvalue(), ({ k } as usize))),
        ) {
            (__tmp_144, __tmp_145) => {
                (*__tmp_145) = (*__tmp_145) + __tmp_144;
                (*__tmp_145)
            }
        })
    };
    let mut simple: i32 = {
        (match (
            { 2 },
            &mut (*CxxVector::element((&mut v).bind_lvalue(), ({ k } as usize))),
        ) {
            (__tmp_146, __tmp_147) => {
                (*__tmp_147) = __tmp_146;
                (*__tmp_147)
            }
        })
    };
    let mut member: i32 = {
        (match (
            { 4 },
            &mut ((*CxxVector::element((&mut ps).bind_lvalue(), ({ k } as usize))).f),
        ) {
            (__tmp_148, __tmp_149) => {
                (*__tmp_149) = __tmp_148;
                (*__tmp_149)
            }
        })
    };
    object!(g, CxxVector<CxxVector<i32>>, |g| {
        temporary!(__tmp_150: CxxVector<i32> = ZeroInitialization::zero_init());
        Constructor::constructor(
            (g),
            (
                2_usize,
                (temporary!(
                    __tmp_150,
                    Constructor::constructor(
                        (&raw mut __tmp_150),
                        (2_usize, (&mut (10)).bind_lvalue_const())
                    )
                ))
                .bind_lvalue_const(),
            ),
        )
    });
    let mut nested: i32 = {
        (match (
            { 5 },
            &mut (*CxxVector::element(
                (&mut *CxxVector::element((&mut g).bind_lvalue(), ({ k } as usize))).bind_lvalue(),
                ({ k } as usize),
            )),
        ) {
            (__tmp_151, __tmp_152) => {
                (*__tmp_152) = __tmp_151;
                (*__tmp_152)
            }
        })
    };
    let mut row: [u32; 2] = [10_u32, 20_u32];
    let mut pointers: [*mut u32; 2] = [row.as_mut_ptr(), row.as_mut_ptr()];
    let mut rows: *mut *mut u32 = pointers.as_mut_ptr();
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut indirect: u32 = {
        ({
            (*{ (*{ rows }.offset(({ i }) as isize)) }.offset(({ j }) as isize)) = 3_u32;
            (*{ (*{ rows }.offset(({ i }) as isize)) }.offset(({ j }) as isize))
        })
    };
    libc::printf(
        c"containers %u %u %d %u %u %u %d %d %d %d %u\n".as_ptr() as *const libc::c_char,
        (({ (*CxxVector::element((&mut buf).bind_lvalue(), ({ k } as usize))) }) as u32),
        ({ a[({ k } as usize)] }),
        ({ s[({ k } as usize)] } as i32),
        ({ (*CxxVector::element((&mut owner.counts).bind_lvalue(), ({ k } as usize))) }),
        ({ (*CxxVector::element(({ vr }).bind_lvalue(), ({ k } as usize))) }),
        ({ (*CxxVector::element((&mut ps).bind_lvalue(), ({ k } as usize))).u }),
        ({ compound }),
        ({ simple }),
        ({ member }),
        ({ nested }),
        ({ indirect }),
    );
    let mut it: RandomAccessIterator<i32> = CxxVector::begin((&mut v).bind_lvalue());
    let mut iterator_value: u32 = ({
        (match (
            { 1_u32 },
            &mut (*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()),
        ) {
            (__tmp_153, __tmp_154) => {
                (*__tmp_154) = (((*__tmp_154) as u32).wrapping_add(__tmp_153)) as i32;
                (*__tmp_154)
            }
        })
    } as u32);
    let mut m: Map<i32, (i32, u32)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe { Destructible::destroy(__p) });
    (*m.subscript(&k, || 0_u32)) = 10_u32;
    let mut mapped_value: u32 = {
        (match ({ 1_u32 }, &mut (*m.subscript(&k, || 0_u32))) {
            (__tmp_155, __tmp_156) => {
                (*__tmp_156) = (*__tmp_156).wrapping_add(__tmp_155);
                (*__tmp_156)
            }
        })
    };
    libc::printf(
        c"nonflat values %u %u\n".as_ptr() as *const libc::c_char,
        ({ iterator_value }),
        ({ mapped_value }),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Counts_59 {
    pub counts: CxxVector<u32>,
}
impl Counts_59 {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).counts));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair_60 {
    pub u: u32,
    pub f: i32,
}
pub unsafe fn test_library_call_61() {
    let mut n: i32 = 0;
    let mut p: *mut i32 = (&mut n as *mut i32);
    n = ((((libc::puts(c"library call".as_ptr())) >= (0)) as i32) + (1));
    libc::printf(
        c"library call %d\n".as_ptr() as *const libc::c_char,
        ({ (*{ p }) }),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_stable_containers_58();
    test_scoped_pointer_selectors_55();
    let mut a: [i32; 2] = [10, 20];
    let mut index: i32 = 1;
    let mut value: i32 = {
        ({
            a[({ index }) as usize] = 99;
            a[({ index }) as usize]
        })
    };
    libc::printf(
        c"stable index %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ index }),
        ({ value }),
        ({ a[(0) as usize] }),
        ({ a[(1) as usize] }),
    );
    value = {
        ({
            a[(({ index }) - (1)) as usize] = 42;
            a[(({ index }) - (1)) as usize]
        })
    };
    libc::printf(
        c"stable arithmetic %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ value }),
        ({ a[(0) as usize] }),
        ({ a[(1) as usize] }),
    );
    let mut selector: Index_62 = Index_62 { value: 1 };
    value = {
        ({
            a[({ selector.value }) as usize] = 88;
            a[({ selector.value }) as usize]
        })
    };
    let mut rows: [[i32; 2]; 2] = [[1, 2], [3, 4]];
    let mut row_value: i32 = {
        ({
            rows[({ index }) as usize][({ index }) as usize] = 55;
            rows[({ index }) as usize][({ index }) as usize]
        })
    };
    libc::printf(
        c"stable composite %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ value }),
        ({ a[(1) as usize] }),
        ({ row_value }),
    );
    let alias: *mut i32 = &mut a[(0) as usize];
    (*alias) = 0;
    value = {
        (match ({ 1 }, &mut (a[({ (*alias) }) as usize])) {
            (__tmp_157, __tmp_158) => {
                (*__tmp_158) = __tmp_157;
                (*__tmp_158)
            }
        })
    };
    libc::printf(
        c"aliased index %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ value }),
        ({ a[(0) as usize] }),
        ({ a[(1) as usize] }),
    );
    let mut pointer: *mut i32 = a.as_mut_ptr();
    let reference: *mut [i32; 2] = &mut a;
    value = {
        ({
            (*{ pointer }.offset(({ index }) as isize)) = 66;
            (*{ pointer }.offset(({ index }) as isize))
        })
    };
    let mut reference_value: i32 = {
        ({
            (*reference)[({ index }) as usize] = 77;
            (*reference)[({ index }) as usize]
        })
    };
    let mut deref_value: i32 = {
        ({
            (*{ pointer }) = 55;
            (*{ pointer })
        })
    };
    libc::printf(
        c"stable indirect %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ value }),
        ({ reference_value }),
        ({ deref_value }),
        ({ a[(0) as usize] }),
        ({ a[(1) as usize] }),
    );
    let mut indices: [i32; 2] = [1, 0];
    value = {
        ({
            (*{ pointer }.offset(({ selector.value }) as isize)) = 55;
            (*{ pointer }.offset(({ selector.value }) as isize))
        })
    };
    reference_value = {
        ({
            (*reference)[({ indices[(0) as usize] }) as usize] = 44;
            (*reference)[({ indices[(0) as usize] }) as usize]
        })
    };
    deref_value = {
        ({
            (*({ pointer }.offset(({ selector.value }) as isize))) = 33;
            (*({ pointer }.offset(({ selector.value }) as isize)))
        })
    };
    libc::printf(
        c"aggregate selectors %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ value }),
        ({ reference_value }),
        ({ deref_value }),
        ({ a[(1) as usize] }),
    );
    let mut owner: Owner_63 = Owner_63 {
        values: [0, 20],
        index: 0,
    };
    value = {
        (match (
            { 1 },
            &mut (owner.values[({ owner.values[(0) as usize] }) as usize]),
        ) {
            (__tmp_159, __tmp_160) => {
                (*__tmp_160) = __tmp_159;
                (*__tmp_160)
            }
        })
    };
    reference_value = {
        ({
            owner.values[({ owner.index }) as usize] = 11;
            owner.values[({ owner.index }) as usize]
        })
    };
    libc::printf(
        c"owner selectors %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ({ value }),
        ({ reference_value }),
        ({ owner.values[(0) as usize] }),
        ({ owner.values[(1) as usize] }),
    );
    let mut alias_selector: Index_62 = Index_62 { value: 0 };
    let mut member_alias: *mut i32 = (&mut alias_selector.value as *mut i32);
    value = {
        (match (
            { 1 },
            &mut (*{ member_alias }.offset(({ alias_selector.value }) as isize)),
        ) {
            (__tmp_161, __tmp_162) => {
                (*__tmp_162) = __tmp_161;
                (*__tmp_162)
            }
        })
    };
    libc::printf(
        c"member alias %d %d\n".as_ptr() as *const libc::c_char,
        ({ value }),
        ({ alias_selector.value }),
    );
    let mut self_index: i32 = 0;
    let mut self_: *mut i32 = (&mut self_index as *mut i32);
    value = {
        (match ({ 1 }, &mut (*{ self_ }.offset(({ self_index }) as isize))) {
            (__tmp_163, __tmp_164) => {
                (*__tmp_164) = __tmp_163;
                (*__tmp_164)
            }
        })
    };
    libc::printf(
        c"aliased indirect %d %d\n".as_ptr() as *const libc::c_char,
        ({ value }),
        ({ self_index }),
    );
    let mut captured_index: i32 = 0;
    let mut captured_pointer: *mut i32 = (&mut captured_index as *mut i32);
    let mut assign_captured: FnPtr<fn() -> i32> = lambda!(
        {
            let captured_pointer: *mut *mut i32 = &mut captured_pointer;
            let captured_index: *mut i32 = &mut captured_index;
        },
        || -> i32 {
            return {
                (match (
                    { 10000 },
                    &mut (*{ (*captured_pointer) }.offset(({ (*captured_index) }) as isize)),
                ) {
                    (__tmp_165, __tmp_166) => {
                        (*__tmp_166) = __tmp_165;
                        (*__tmp_166)
                    }
                })
            };
        }
    );
    value = (assign_captured.call()).clone();
    libc::printf(
        c"captured indirect %d %d\n".as_ptr() as *const libc::c_char,
        ({ value }),
        ({ captured_index }),
    );
    test_local_members_48();
    test_global_members_49();
    test_static_members_50();
    test_reference_members_5();
    test_reference_members_7();
    test_reference_members_9();
    test_pointer_elements_11();
    test_reference_pointer_13();
    test_reference_subfields_15();
    test_reference_subfields_18();
    test_captured_alias_21();
    test_0();
    test_1();
    test_2();
    test_comma_3();
    test_comma_4();
    let mut values: [u32; 2] = [10_u32, 20_u32];
    let ref_: *mut [u32; 2] = &mut values;
    let mut i: i32 = 0;
    let mut result: u32 = {
        (match (
            { 5_u32 },
            &mut ((*({
                i.prefix_inc();
                { ref_ }
            }))[(0) as usize]),
        ) {
            (__tmp_167, __tmp_168) => {
                (*__tmp_168) = (*__tmp_168).wrapping_add(__tmp_167);
                (*__tmp_168)
            }
        })
    };
    libc::printf(
        c"array reference %d %u %u\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result }),
        ({ values[(0) as usize] }),
    );
    test_borrows_29();
    test_binding_35();
    test_library_call_61();
    test_alias_scopes_40(10_i16);
    test_boxed_array_41();
    test_boxed_array_43();
    let mut global_result: u32 = {
        (match (
            { 1_u32 },
            &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_array_45))[({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_array_45))[(0) as usize]
            })
                as usize]),
        ) {
            (__tmp_169, __tmp_170) => {
                (*__tmp_170) = (*__tmp_170).wrapping_add(__tmp_169);
                (*__tmp_170)
            }
        })
    };
    libc::printf(
        c"global array %u %u\n".as_ptr() as *const libc::c_char,
        ({ global_result }),
        ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut global_array_45))[(0) as usize] }),
    );
    i = 0;
    result = {
        (match (
            { 1_u32 },
            &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_rows_46))[({
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_rows_46))
                    [(i.postfix_inc()) as usize][(0) as usize]
            })
                as usize][(0) as usize]),
        ) {
            (__tmp_171, __tmp_172) => {
                (*__tmp_172) = (*__tmp_172).wrapping_add(__tmp_171);
                (*__tmp_172)
            }
        })
    };
    libc::printf(
        c"nested array %d %u %u %u\n".as_ptr() as *const libc::c_char,
        ({ i }),
        ({ result }),
        ({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_rows_46))[(0) as usize]
                [(0) as usize]
        }),
        ({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_rows_46))[(1) as usize]
                [(0) as usize]
        }),
    );
    return 0;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Index_62 {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Owner_63 {
    pub values: [i32; 2],
    pub index: i32,
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_22);
    std::cell::LazyCell::force(&*&raw const global_record_25);
    std::cell::LazyCell::force(&*&raw const targets_27);
    std::cell::LazyCell::force(&*&raw const cursor_28);
    std::cell::LazyCell::force(&*&raw const selected_values_34);
    std::cell::LazyCell::force(&*&raw const initializer_target_37);
    std::cell::LazyCell::force(&*&raw const initializer_result_39);
    std::cell::LazyCell::force(&*&raw const global_array_45);
    std::cell::LazyCell::force(&*&raw const global_rows_46);
    std::cell::LazyCell::force(&*&raw const global_members_47);
    std::cell::LazyCell::force(&*&raw const scoped_values_52);
    std::cell::LazyCell::force(&*&raw const scoped_pointers_53);
    std::cell::LazyCell::force(&*&raw const scoped_record_54);
}
