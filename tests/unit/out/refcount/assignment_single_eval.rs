extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let mut a: [u32; 3] = [10_u32, 20_u32, 30_u32];
    let mut i: i32 = 0;
    {
        match ({ 5_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_0, __tmp_1) => {
                (*__tmp_1) = (((*__tmp_1) as u32).wrapping_add((__tmp_0 as u32))) as u32;
            }
        }
    };
    printf!(
        b"void %d %d %d\n",
        i,
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    i = 0;
    let mut sum: u32 = ({
        match ({ 2_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_2, __tmp_3) => {
                (*__tmp_3) = (((*__tmp_3) as u32).wrapping_add((__tmp_2 as u32))) as u32;
                (*__tmp_3).clone()
            }
        }
    });
    printf!(
        b"compound %d %d %d %d\n",
        i,
        (sum as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    i = 0;
    let mut assigned: u32 = ({
        match ({ 99_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_4, __tmp_5) => {
                (*__tmp_5) = __tmp_4;
                (*__tmp_5).clone()
            }
        }
    });
    printf!(
        b"simple %d %d %d %d\n",
        i,
        (assigned as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    let mut plain: u32 = 10_u32;
    plain = { (plain).wrapping_add(5_u32) };
    let mut plain_result: u32 = ({
        plain = { (plain).wrapping_add(2_u32) };
        plain
    });
    printf!(b"plain %d %d\n", (plain_result as i32), (plain as i32));
    i = 0;
    {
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
        }
    };
    printf!(
        b"rhs target %d %d %d\n",
        i,
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    a[(0) as usize] = 0_u32;
    let mut selected: u32 = ({
        match ({ 1_u32 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_8, __tmp_9) => {
                (*__tmp_9) = (((*__tmp_9) as u32).wrapping_add((__tmp_8 as u32))) as u32;
                (*__tmp_9).clone()
            }
        }
    });
    printf!(
        b"self compound %d %d %d\n",
        (selected as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    a[(0) as usize] = 0_u32;
    selected = ({
        match ({ 1_u32 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_10, __tmp_11) => {
                (*__tmp_11) = __tmp_10;
                (*__tmp_11).clone()
            }
        }
    });
    printf!(
        b"self simple %d %d %d\n",
        (selected as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
}
pub fn test_1() {
    let mut a: [i16; 3] = [10_i16, 20_i16, 30_i16];
    let mut i: i32 = 0;
    {
        match ({ 5 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_12, __tmp_13) => {
                (*__tmp_13) = (((*__tmp_13) as i32) + (__tmp_12 as i32)) as i16;
            }
        }
    };
    printf!(
        b"void %d %d %d\n",
        i,
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    i = 0;
    let mut sum: i16 = ({
        match ({ 2 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_14, __tmp_15) => {
                (*__tmp_15) = (((*__tmp_15) as i32) + (__tmp_14 as i32)) as i16;
                (*__tmp_15).clone()
            }
        }
    });
    printf!(
        b"compound %d %d %d %d\n",
        i,
        (sum as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    i = 0;
    let mut assigned: i16 = ({
        match ({ 99_i16 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_16, __tmp_17) => {
                (*__tmp_17) = __tmp_16;
                (*__tmp_17).clone()
            }
        }
    });
    printf!(
        b"simple %d %d %d %d\n",
        i,
        (assigned as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    let mut plain: i16 = 10_i16;
    plain = { ((plain as i32) + 5) as i16 };
    let mut plain_result: i16 = ({
        plain = { ((plain as i32) + 2) as i16 };
        plain
    });
    printf!(b"plain %d %d\n", (plain_result as i32), (plain as i32));
    i = 0;
    {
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
        }
    };
    printf!(
        b"rhs target %d %d %d\n",
        i,
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    a[(0) as usize] = 0_i16;
    let mut selected: i16 = ({
        match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_20, __tmp_21) => {
                (*__tmp_21) = (((*__tmp_21) as i32) + (__tmp_20 as i32)) as i16;
                (*__tmp_21).clone()
            }
        }
    });
    printf!(
        b"self compound %d %d %d\n",
        (selected as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    a[(0) as usize] = 0_i16;
    selected = ({
        match ({ 1_i16 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_22, __tmp_23) => {
                (*__tmp_23) = __tmp_22;
                (*__tmp_23).clone()
            }
        }
    });
    printf!(
        b"self simple %d %d %d\n",
        (selected as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
}
pub fn test_2() {
    let mut a: [i32; 3] = [10, 20, 30];
    let mut i: i32 = 0;
    a[(i.postfix_inc()) as usize] += 5;
    printf!(b"void %d %d %d\n", i, a[(0) as usize], a[(1) as usize]);
    i = 0;
    let mut sum: i32 = ({
        match ({ 2 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_24, __tmp_25) => {
                (*__tmp_25) = (((*__tmp_25) as i32) + (__tmp_24 as i32)) as i32;
                (*__tmp_25).clone()
            }
        }
    });
    printf!(
        b"compound %d %d %d %d\n",
        i,
        sum,
        a[(0) as usize],
        a[(1) as usize]
    );
    i = 0;
    let mut assigned: i32 = ({
        match ({ 99 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_26, __tmp_27) => {
                (*__tmp_27) = __tmp_26;
                (*__tmp_27).clone()
            }
        }
    });
    printf!(
        b"simple %d %d %d %d\n",
        i,
        assigned,
        a[(0) as usize],
        a[(1) as usize]
    );
    let mut plain: i32 = 10;
    plain += 5;
    let mut plain_result: i32 = ({
        plain += 2;
        plain
    });
    printf!(b"plain %d %d\n", plain_result, plain);
    i = 0;
    let __rhs = {
        i = 1;
        5
    };
    a[(i) as usize] += __rhs;
    printf!(
        b"rhs target %d %d %d\n",
        i,
        a[(0) as usize],
        a[(1) as usize]
    );
    a[(0) as usize] = 0;
    let mut selected: i32 = ({
        match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_28, __tmp_29) => {
                (*__tmp_29) = (((*__tmp_29) as i32) + (__tmp_28 as i32)) as i32;
                (*__tmp_29).clone()
            }
        }
    });
    printf!(
        b"self compound %d %d %d\n",
        selected,
        a[(0) as usize],
        a[(1) as usize]
    );
    a[(0) as usize] = 0;
    selected = ({
        match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_30, __tmp_31) => {
                (*__tmp_31) = __tmp_30;
                (*__tmp_31).clone()
            }
        }
    });
    printf!(
        b"self simple %d %d %d\n",
        selected,
        a[(0) as usize],
        a[(1) as usize]
    );
}
pub fn test_comma_3() {
    let x: Value<u32> = Rc::new(RefCell::new(10_u32));
    let mut i: i32 = 0;
    {
        match (
            { 5_u32 },
            &({
                i.prefix_inc();
                x.as_pointer()
            }),
        ) {
            (__tmp_32, __tmp_33) => __tmp_33.with_mut(|__tmp_33| {
                (*__tmp_33) = (((*__tmp_33) as u32).wrapping_add((__tmp_32 as u32))) as u32;
            }),
        }
    };
    printf!(b"direct void %d %d\n", i, ((*x.borrow()) as i32));
    let mut result: u32 = ({
        match (
            { 2_u32 },
            &({
                i.prefix_inc();
                x.as_pointer()
            }),
        ) {
            (__tmp_34, __tmp_35) => __tmp_35.with_mut(|__tmp_35| {
                (*__tmp_35) = (((*__tmp_35) as u32).wrapping_add((__tmp_34 as u32))) as u32;
                (*__tmp_35).clone()
            }),
        }
    });
    printf!(
        b"direct compound %d %d %d\n",
        i,
        (result as i32),
        ((*x.borrow()) as i32)
    );
    result = ({
        match (
            { 99_u32 },
            &({
                i.prefix_inc();
                x.as_pointer()
            }),
        ) {
            (__tmp_36, __tmp_37) => __tmp_37.with_mut(|__tmp_37| {
                (*__tmp_37) = __tmp_36;
                (*__tmp_37).clone()
            }),
        }
    });
    printf!(
        b"direct simple %d %d %d\n",
        i,
        (result as i32),
        ((*x.borrow()) as i32)
    );
    let mut p: Ptr<u32> = (x.as_pointer());
    {
        match (
            { 5_u32 },
            &({
                i.prefix_inc();
                (p).clone()
            }),
        ) {
            (__tmp_38, __tmp_39) => __tmp_39.with_mut(|__tmp_39| {
                (*__tmp_39) = (((*__tmp_39) as u32).wrapping_add((__tmp_38 as u32))) as u32;
            }),
        }
    };
    printf!(b"indirect void %d %d\n", i, ((p.read()) as i32));
    let __rhs = ({
        match (
            { 2_u32 },
            &({
                i.prefix_inc();
                (p).clone()
            }),
        ) {
            (__tmp_40, __tmp_41) => __tmp_41.with_mut(|__tmp_41| {
                (*__tmp_41) = (((*__tmp_41) as u32).wrapping_add((__tmp_40 as u32))) as u32;
                (*__tmp_41).clone()
            }),
        }
    });
    result = __rhs;
    printf!(
        b"indirect compound %d %d %d\n",
        i,
        (result as i32),
        ((p.read()) as i32)
    );
    let __rhs = ({
        match (
            { 99_u32 },
            &({
                i.prefix_inc();
                (p).clone()
            }),
        ) {
            (__tmp_42, __tmp_43) => __tmp_43.with_mut(|__tmp_43| {
                (*__tmp_43) = __tmp_42;
                (*__tmp_43).clone()
            }),
        }
    });
    result = __rhs;
    printf!(
        b"indirect simple %d %d %d\n",
        i,
        (result as i32),
        ((p.read()) as i32)
    );
}
pub fn test_comma_4() {
    let x: Value<i16> = Rc::new(RefCell::new(10_i16));
    let mut i: i32 = 0;
    {
        match (
            { 5 },
            &({
                i.prefix_inc();
                x.as_pointer()
            }),
        ) {
            (__tmp_44, __tmp_45) => __tmp_45.with_mut(|__tmp_45| {
                (*__tmp_45) = (((*__tmp_45) as i32) + (__tmp_44 as i32)) as i16;
            }),
        }
    };
    printf!(b"direct void %d %d\n", i, ((*x.borrow()) as i32));
    let mut result: i16 = ({
        match (
            { 2 },
            &({
                i.prefix_inc();
                x.as_pointer()
            }),
        ) {
            (__tmp_46, __tmp_47) => __tmp_47.with_mut(|__tmp_47| {
                (*__tmp_47) = (((*__tmp_47) as i32) + (__tmp_46 as i32)) as i16;
                (*__tmp_47).clone()
            }),
        }
    });
    printf!(
        b"direct compound %d %d %d\n",
        i,
        (result as i32),
        ((*x.borrow()) as i32)
    );
    result = ({
        match (
            { 99_i16 },
            &({
                i.prefix_inc();
                x.as_pointer()
            }),
        ) {
            (__tmp_48, __tmp_49) => __tmp_49.with_mut(|__tmp_49| {
                (*__tmp_49) = __tmp_48;
                (*__tmp_49).clone()
            }),
        }
    });
    printf!(
        b"direct simple %d %d %d\n",
        i,
        (result as i32),
        ((*x.borrow()) as i32)
    );
    let mut p: Ptr<i16> = (x.as_pointer());
    {
        match (
            { 5 },
            &({
                i.prefix_inc();
                (p).clone()
            }),
        ) {
            (__tmp_50, __tmp_51) => __tmp_51.with_mut(|__tmp_51| {
                (*__tmp_51) = (((*__tmp_51) as i32) + (__tmp_50 as i32)) as i16;
            }),
        }
    };
    printf!(b"indirect void %d %d\n", i, ((p.read()) as i32));
    let __rhs = ({
        match (
            { 2 },
            &({
                i.prefix_inc();
                (p).clone()
            }),
        ) {
            (__tmp_52, __tmp_53) => __tmp_53.with_mut(|__tmp_53| {
                (*__tmp_53) = (((*__tmp_53) as i32) + (__tmp_52 as i32)) as i16;
                (*__tmp_53).clone()
            }),
        }
    });
    result = __rhs;
    printf!(
        b"indirect compound %d %d %d\n",
        i,
        (result as i32),
        ((p.read()) as i32)
    );
    let __rhs = ({
        match (
            { 99_i16 },
            &({
                i.prefix_inc();
                (p).clone()
            }),
        ) {
            (__tmp_54, __tmp_55) => __tmp_55.with_mut(|__tmp_55| {
                (*__tmp_55) = __tmp_54;
                (*__tmp_55).clone()
            }),
        }
    });
    result = __rhs;
    printf!(
        b"indirect simple %d %d %d\n",
        i,
        (result as i32),
        ((p.read()) as i32)
    );
}
pub fn test_reference_members_5() {
    let index: Value<u32> = Rc::new(RefCell::new(0_u32));
    let other: Value<u32> = Rc::new(RefCell::new(77_u32));
    let mut a: [Slot_6; 2] = [
        Slot_6 {
            value: index.as_pointer(),
        },
        Slot_6 {
            value: other.as_pointer(),
        },
    ];
    {
        match ({ 1_u32 }, {
            let __tmp_57 = (a[(*index.borrow()) as usize].value).clone();
            __tmp_57
        }) {
            (__tmp_56, __tmp_57) => __tmp_57.with_mut(|__tmp_57| {
                (*__tmp_57) = (((*__tmp_57) as u32).wrapping_add((__tmp_56 as u32))) as u32;
            }),
        }
    };
    printf!(
        b"reference void %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            let __tmp_59 = (a[(*index.borrow()) as usize].value).clone();
            __tmp_59
        }) {
            (__tmp_58, __tmp_59) => __tmp_59.with_mut(|__tmp_59| {
                (*__tmp_59) = (((*__tmp_59) as u32).wrapping_add((__tmp_58 as u32))) as u32;
                (*__tmp_59).clone()
            }),
        }
    });
    printf!(
        b"reference compound %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    let __rhs = ({
        match ({ 1_u32 }, {
            let __tmp_61 = (a[(*index.borrow()) as usize].value).clone();
            __tmp_61
        }) {
            (__tmp_60, __tmp_61) => __tmp_61.with_mut(|__tmp_61| {
                (*__tmp_61) = __tmp_60;
                (*__tmp_61).clone()
            }),
        }
    });
    result = __rhs;
    printf!(
        b"reference simple %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    let __rhs = ({
        match ({ 1_u32 }, {
            let __tmp_63 = (a[((*index.borrow_mut()).postfix_inc()) as usize].value).clone();
            __tmp_63
        }) {
            (__tmp_62, __tmp_63) => __tmp_63.with_mut(|__tmp_63| {
                (*__tmp_63) = (((*__tmp_63) as u32).wrapping_add((__tmp_62 as u32))) as u32;
                (*__tmp_63).clone()
            }),
        }
    });
    result = __rhs;
    printf!(
        b"reference effect %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    let __rhs = ({
        match (
            {
                {
                    (*index.borrow_mut()) = 1_u32;
                    2_u32
                }
            },
            {
                let __tmp_65 = (a[(*index.borrow()) as usize].value).clone();
                __tmp_65
            },
        ) {
            (__tmp_64, __tmp_65) => __tmp_65.with_mut(|__tmp_65| {
                (*__tmp_65) = (((*__tmp_65) as u32).wrapping_add((__tmp_64 as u32))) as u32;
                (*__tmp_65).clone()
            }),
        }
    });
    result = __rhs;
    printf!(
        b"reference rhs %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
}
pub fn test_reference_members_7() {
    let index: Value<i16> = Rc::new(RefCell::new(0_i16));
    let other: Value<i16> = Rc::new(RefCell::new(77_i16));
    let mut a: [Slot_8; 2] = [
        Slot_8 {
            value: index.as_pointer(),
        },
        Slot_8 {
            value: other.as_pointer(),
        },
    ];
    {
        match ({ 1 }, {
            let __tmp_67 = (a[(*index.borrow()) as usize].value).clone();
            __tmp_67
        }) {
            (__tmp_66, __tmp_67) => __tmp_67.with_mut(|__tmp_67| {
                (*__tmp_67) = (((*__tmp_67) as i32) + (__tmp_66 as i32)) as i16;
            }),
        }
    };
    printf!(
        b"reference void %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    let mut result: i16 = ({
        match ({ 1 }, {
            let __tmp_69 = (a[(*index.borrow()) as usize].value).clone();
            __tmp_69
        }) {
            (__tmp_68, __tmp_69) => __tmp_69.with_mut(|__tmp_69| {
                (*__tmp_69) = (((*__tmp_69) as i32) + (__tmp_68 as i32)) as i16;
                (*__tmp_69).clone()
            }),
        }
    });
    printf!(
        b"reference compound %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    let __rhs = ({
        match ({ 1_i16 }, {
            let __tmp_71 = (a[(*index.borrow()) as usize].value).clone();
            __tmp_71
        }) {
            (__tmp_70, __tmp_71) => __tmp_71.with_mut(|__tmp_71| {
                (*__tmp_71) = __tmp_70;
                (*__tmp_71).clone()
            }),
        }
    });
    result = __rhs;
    printf!(
        b"reference simple %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    let __rhs = ({
        match ({ 1 }, {
            let __tmp_73 = (a[((*index.borrow_mut()).postfix_inc()) as usize].value).clone();
            __tmp_73
        }) {
            (__tmp_72, __tmp_73) => __tmp_73.with_mut(|__tmp_73| {
                (*__tmp_73) = (((*__tmp_73) as i32) + (__tmp_72 as i32)) as i16;
                (*__tmp_73).clone()
            }),
        }
    });
    result = __rhs;
    printf!(
        b"reference effect %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    let __rhs = ({
        match (
            {
                ({
                    (*index.borrow_mut()) = 1_i16;
                    2_i16
                } as i32)
            },
            {
                let __tmp_75 = (a[(*index.borrow()) as usize].value).clone();
                __tmp_75
            },
        ) {
            (__tmp_74, __tmp_75) => __tmp_75.with_mut(|__tmp_75| {
                (*__tmp_75) = (((*__tmp_75) as i32) + (__tmp_74 as i32)) as i16;
                (*__tmp_75).clone()
            }),
        }
    });
    result = __rhs;
    printf!(
        b"reference rhs %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(8)]
pub struct Slot_6 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<u32>,
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(8)]
pub struct Slot_8 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<i16>,
}
pub fn test_reference_pointer_9() {
    let p: Value<Ptr<Node_10>> = Rc::new(RefCell::new(Ptr::<Node_10>::null()));
    let q: Value<Ptr<Node_10>> = Rc::new(RefCell::new(Ptr::<Node_10>::null()));
    let first: Value<Node_10> = Rc::new(RefCell::new(Node_10 {
        link: p.as_pointer(),
    }));
    let second: Value<Node_10> = Rc::new(RefCell::new(Node_10 {
        link: q.as_pointer(),
    }));
    (*p.borrow_mut()) = (first.as_pointer());
    (*q.borrow_mut()) = (first.as_pointer());
    let mut result: Ptr<Node_10> = ({
        match ({ (second.as_pointer()) }, {
            let __tmp_77 = ((*p.borrow()).with(|__s| __s.link.clone())).clone();
            __tmp_77
        }) {
            (__tmp_76, __tmp_77) => __tmp_77.with_mut(|__tmp_77| {
                (*__tmp_77) = __tmp_76;
                (*__tmp_77).clone()
            }),
        }
    });
    printf!(
        b"reference pointer %d %d\n",
        (({ (*p.borrow()).clone() } == { (second.as_pointer()) }) as i32),
        (({ (result).clone() } == { (second.as_pointer()) }) as i32)
    );
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(8)]
pub struct Node_10 {
    #[offset(0)]
    #[byte_size(8)]
    pub link: Ptr<Ptr<Node_10>>,
}
pub fn test_reference_subfields_11() {
    let index: Value<Index_12> = Rc::new(RefCell::new(Index_12 { value: 0_u32 }));
    let other: Value<Index_12> = Rc::new(RefCell::new(Index_12 { value: 77_u32 }));
    let mut a: [Slot_13; 2] = [
        Slot_13 {
            ref_: index.as_pointer(),
        },
        Slot_13 {
            ref_: other.as_pointer(),
        },
    ];
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            let __tmp_79 = (field!(a[({ (*index.borrow()).value }) as usize].ref_, value)).clone();
            __tmp_79
        }) {
            (__tmp_78, __tmp_79) => __tmp_79.with_mut(|__tmp_79| {
                (*__tmp_79) = (((*__tmp_79) as u32).wrapping_add((__tmp_78 as u32))) as u32;
                (*__tmp_79).clone()
            }),
        }
    });
    printf!(
        b"reference subfield compound %d %d %d\n",
        (result as i32),
        ({ (*index.borrow()).value } as i32),
        ({ (*other.borrow()).value } as i32)
    );
    (*index.borrow_mut()).value = 0_u32;
    result = ({
        match ({ 1_u32 }, {
            let __tmp_81 = (field!(a[({ (*index.borrow()).value }) as usize].ref_, value)).clone();
            __tmp_81
        }) {
            (__tmp_80, __tmp_81) => __tmp_81.with_mut(|__tmp_81| {
                (*__tmp_81) = __tmp_80;
                (*__tmp_81).clone()
            }),
        }
    });
    printf!(
        b"reference subfield simple %d %d %d\n",
        (result as i32),
        ({ (*index.borrow()).value } as i32),
        ({ (*other.borrow()).value } as i32)
    );
}
pub fn test_reference_subfields_14() {
    let index: Value<Index_15> = Rc::new(RefCell::new(Index_15 { value: 0_i16 }));
    let other: Value<Index_15> = Rc::new(RefCell::new(Index_15 { value: 77_i16 }));
    let mut a: [Slot_16; 2] = [
        Slot_16 {
            ref_: index.as_pointer(),
        },
        Slot_16 {
            ref_: other.as_pointer(),
        },
    ];
    let mut result: i16 = ({
        match ({ 1 }, {
            let __tmp_83 = (field!(a[({ (*index.borrow()).value }) as usize].ref_, value)).clone();
            __tmp_83
        }) {
            (__tmp_82, __tmp_83) => __tmp_83.with_mut(|__tmp_83| {
                (*__tmp_83) = (((*__tmp_83) as i32) + (__tmp_82 as i32)) as i16;
                (*__tmp_83).clone()
            }),
        }
    });
    printf!(
        b"reference subfield compound %d %d %d\n",
        (result as i32),
        ({ (*index.borrow()).value } as i32),
        ({ (*other.borrow()).value } as i32)
    );
    (*index.borrow_mut()).value = 0_i16;
    result = ({
        match ({ 1_i16 }, {
            let __tmp_85 = (field!(a[({ (*index.borrow()).value }) as usize].ref_, value)).clone();
            __tmp_85
        }) {
            (__tmp_84, __tmp_85) => __tmp_85.with_mut(|__tmp_85| {
                (*__tmp_85) = __tmp_84;
                (*__tmp_85).clone()
            }),
        }
    });
    printf!(
        b"reference subfield simple %d %d %d\n",
        (result as i32),
        ({ (*index.borrow()).value } as i32),
        ({ (*other.borrow()).value } as i32)
    );
}
#[derive(Copy, Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(4)]
pub struct Index_12 {
    #[offset(0)]
    pub value: u32,
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(8)]
pub struct Slot_13 {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<Index_12>,
}
#[derive(Copy, Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(2)]
pub struct Index_15 {
    #[offset(0)]
    pub value: i16,
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(8)]
pub struct Slot_16 {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<Index_15>,
}
pub fn test_captured_alias_17() {
    let x: Value<i16> = Rc::new(RefCell::new(10_i16));
    let p: Value<Ptr<i16>> = Rc::new(RefCell::new((x.as_pointer())));
    let f: Value<FnPtr<fn() -> i16>> = Rc::new(RefCell::new(lambda!(
        {
            let x: Ptr<i16> = x.as_pointer();
            let p: Ptr<Ptr<i16>> = p.as_pointer();
        },
        || -> i16 {
            return ({
                match (
                    {
                        {
                            (p.read()).write((-1_i32 as i16));
                            0.5_f64
                        }
                    },
                    &(x),
                ) {
                    (__tmp_86, __tmp_87) => __tmp_87.with_mut(|__tmp_87| {
                        (*__tmp_87) = (((*__tmp_87) as f64) + (__tmp_86 as f64)) as i16;
                        (*__tmp_87).clone()
                    }),
                }
            });
        }
    )));
    let mut result: i32 = (({ (*f.borrow()).call() }) as i32);
    printf!(
        b"captured outer alias %d %d\n",
        result,
        ((*x.borrow()) as i32)
    );
}
thread_local!(
    pub static global_18: Value<i32> = Rc::new(RefCell::new(10));
);
pub fn observe_global_19(mut assigned: i32) -> i32 {
    return (assigned + global_18.with(|rc| *rc.borrow()));
}
pub fn observe_20(mut assigned: i32, mut stored: Ptr<i32>) -> i32 {
    return ({ assigned } + { (stored.read()) });
}
#[derive(Copy, Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(4)]
pub struct GlobalRecord_Inner {
    #[offset(0)]
    pub value: i32,
}
#[derive(Copy, Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(4)]
pub struct GlobalRecord {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: GlobalRecord_Inner,
}
thread_local!(
    pub static global_record_21: Value<GlobalRecord> = Rc::new(RefCell::new(GlobalRecord {
        inner: GlobalRecord_Inner { value: 10 },
    }));
);
pub fn observe_record_22(mut assigned: i32) -> i32 {
    return (assigned + { global_record_21.with(|rc| *rc.borrow()).inner.value });
}
thread_local!(
    pub static targets_23: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([10, 20])));
);
thread_local!(
    pub static cursor_24: Value<Ptr<i32>> = Rc::new(RefCell::new(targets_23.with(|v| v.decay())));
);
pub fn test_borrows_25() {
    printf!(
        b"%d\n",
        ({
            observe_global_19({
                global_18.with(|rc| *rc.borrow_mut() = 99);
                global_18.with(|rc| *rc.borrow())
            })
        })
    );
    printf!(
        b"%d\n",
        ({
            observe_global_19({
                global_18.with(|rc| *rc.borrow_mut() += 5);
                global_18.with(|rc| *rc.borrow())
            })
        })
    );
    printf!(
        b"%d\n",
        ({
            observe_global_19({
                let __rhs = ({ observe_20(0, (global_18.with(|v| v.as_pointer()))) });
                global_18.with(|rc| *rc.borrow_mut() = __rhs);
                global_18.with(|rc| *rc.borrow())
            })
        })
    );
    let mut assigned: i32 = (({
        let __tmp_88 = {
            promoted_26.with(|rc| *rc.borrow_mut() = (-1_i32 as i16));
            0.5_f64
        };
        {
            let rhs_0 = ((promoted_26.with(|rc| *rc.borrow()) as f64) + (__tmp_88 as f64)) as i16;
            promoted_26.with(|rc| *rc.borrow_mut() = rhs_0);
            promoted_26.with(|rc| *rc.borrow())
        }
    }) as i32);
    printf!(
        b"%d %d\n",
        assigned,
        (promoted_26.with(|rc| *rc.borrow()) as i32)
    );
    let aliased: Value<i16> = Rc::new(RefCell::new(10_i16));
    let mut alias: Ptr<i16> = (aliased.as_pointer());
    assigned = (({
        match (
            {
                {
                    alias.write((-1_i32 as i16));
                    0.5_f64
                }
            },
            &mut (*aliased.borrow_mut()),
        ) {
            (__tmp_89, __tmp_90) => {
                (*__tmp_90) = (((*__tmp_90) as f64) + (__tmp_89 as f64)) as i16;
                (*__tmp_90).clone()
            }
        }
    }) as i32);
    printf!(b"%d %d\n", assigned, ((*aliased.borrow()) as i32));
    let mut enabled: bool = ({
        let __tmp_91 = {
            ({ observe_20(0, (global_18.with(|v| v.as_pointer()))) });
            0.5_f64
        };
        {
            let rhs_0 = ((flag_27.with(|rc| *rc.borrow()) as u8 as f64) + (__tmp_91 as f64)) != 0.0;
            flag_27.with(|rc| *rc.borrow_mut() = rhs_0);
            flag_27.with(|rc| *rc.borrow())
        }
    });
    printf!(
        b"%d %d\n",
        (enabled as i32),
        (flag_27.with(|rc| *rc.borrow()) as i32)
    );
    printf!(
        b"%d\n",
        ({
            observe_record_22({
                match (
                    { 99 },
                    &mut ((*global_record_21.with(Value::clone).borrow_mut())
                        .inner
                        .value),
                ) {
                    (__tmp_92, __tmp_93) => {
                        (*__tmp_93) = __tmp_92;
                        (*__tmp_93).clone()
                    }
                }
            })
        })
    );
    let mut shifted: Ptr<i32> = ({
        let __tmp_94 = {
            cursor_24
                .with(|rc| *rc.borrow_mut() = targets_23.with(|v| v.decay()).offset((1) as isize));
            1
        };
        cursor_24.with(|rc| *rc.borrow_mut() -= (__tmp_94 as isize));
        (*cursor_24.with(Value::clone).borrow()).clone()
    });
    printf!(
        b"%d %d\n",
        (({ (*cursor_24.with(Value::clone).borrow()).clone() } == {
            targets_23.with(|v| v.decay())
        }) as i32),
        (({ (shifted).clone() } == { (*cursor_24.with(Value::clone).borrow()).clone() }) as i32)
    );
    let local: Value<i32> = Rc::new(RefCell::new(10));
    printf!(
        b"%d\n",
        ({
            let _assigned: i32 = {
                (*local.borrow_mut()) = 99;
                (*local.borrow())
            };
            let _stored: Ptr<i32> = (local.as_pointer());
            observe_20(_assigned, _stored)
        })
    );
    printf!(
        b"%d\n",
        ({
            let _assigned: i32 = {
                (*local.borrow_mut()) += 5;
                (*local.borrow())
            };
            let _stored: Ptr<i32> = (local.as_pointer());
            observe_20(_assigned, _stored)
        })
    );
    let record: Value<Record_28> = Rc::new(RefCell::new(Record_28 { value: 10 }));
    printf!(
        b"%d\n",
        ({
            let _assigned: i32 = {
                (*record.borrow_mut()).value = 99;
                { (*record.borrow()).value }
            };
            let _stored: Ptr<i32> = (field_ptr!(record.as_pointer(), value));
            observe_20(_assigned, _stored)
        })
    );
    printf!(
        b"%d\n",
        ({
            let _assigned: i32 = {
                (*record.borrow_mut()).value += 5;
                { (*record.borrow()).value }
            };
            let _stored: Ptr<i32> = (field_ptr!(record.as_pointer(), value));
            observe_20(_assigned, _stored)
        })
    );
    let first: Value<Link_29> = <Value<Link_29>>::default();
    *first.borrow_mut() = Link_29 {
        next: (first.as_pointer()),
    };
    let second: Value<Link_29> = Rc::new(RefCell::new(Link_29 {
        next: (first.as_pointer()),
    }));
    let selector: Ptr<Ptr<Link_29>> = field_ptr!(first.as_pointer(), next);
    let mut selected: Ptr<Link_29> = ({
        match (
            { (second.as_pointer()) },
            &(field!((selector.read()), next)),
        ) {
            (__tmp_95, __tmp_96) => __tmp_96.with_mut(|__tmp_96| {
                (*__tmp_96) = __tmp_95;
                (*__tmp_96).clone()
            }),
        }
    });
    printf!(
        b"%d %d\n",
        (({ (selected).clone() } == { (second.as_pointer()) }) as i32),
        (({ { (*first.borrow()).next.clone() } } == { (second.as_pointer()) }) as i32)
    );
    let values: Value<Vec<i32>> = Rc::new(RefCell::new(vec![10; 1_usize]));
    printf!(
        b"%d\n",
        ({
            let _assigned: i32 = {
                (*values.borrow_mut())[0_usize] = 99;
                { (*values.borrow())[0_usize] }
            };
            let _stored: Ptr<i32> = (values.decay().offset(0_usize));
            observe_20(_assigned, _stored)
        })
    );
    printf!(
        b"%d\n",
        ({
            let _assigned: i32 = {
                (*values.borrow_mut())[0_usize] += 5;
                { (*values.borrow())[0_usize] }
            };
            let _stored: Ptr<i32> = (values.decay().offset(0_usize));
            observe_20(_assigned, _stored)
        })
    );
}
thread_local!(
    static promoted_26: Value<i16> = Rc::new(RefCell::new(10_i16));
);
thread_local!(
    static flag_27: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(Copy, Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(4)]
pub struct Record_28 {
    #[offset(0)]
    pub value: i32,
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(8)]
pub struct Link_29 {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<Link_29>,
}
thread_local!(
    pub static selected_values_30: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::new([0_u32, 20_u32, 30_u32])));
);
#[derive(Copy, Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(1)]
pub struct IndexedBinding {}
pub fn test_binding_31() {
    let owner: Value<IndexedBinding> = Rc::new(RefCell::new(<IndexedBinding>::default()));
    let __decomp_32: Ptr<IndexedBinding> = owner.as_pointer();
    let value: Ptr<u32> = ({ IndexedBindingImpl::get_1_0(&__decomp_32) });
    let mut result: u32 = ({
        match ({ 1_u32 }, &({ IndexedBindingImpl::get_1_0(&__decomp_32) })) {
            (__tmp_97, __tmp_98) => __tmp_98.with_mut(|__tmp_98| {
                (*__tmp_98) = (((*__tmp_98) as u32).wrapping_add((__tmp_97 as u32))) as u32;
                (*__tmp_98).clone()
            }),
        }
    });
    printf!(
        b"binding compound %u %u\n",
        result,
        ({
            let __idx0 = (0) as usize;
            selected_values_30.with(|rc| rc.borrow()[__idx0])
        })
    );
}
thread_local!(
    pub static initializer_target_33: Value<u32> = Rc::new(RefCell::new(10_u32));
);
pub fn mutate_initializer_34() -> u32 {
    initializer_target_33.with(|rc| *rc.borrow_mut() = 20_u32);
    return 1_u32;
}
thread_local!(
    pub static initializer_result_35: Value<u32> = Rc::new(RefCell::new(
        ({
            let __tmp_99 = ({ mutate_initializer_34() });
            {
                let rhs_0 = ((initializer_target_33.with(|rc| *rc.borrow()) as u32)
                    .wrapping_add((__tmp_99 as u32))) as u32;
                {
                    let __rhs = rhs_0;
                    initializer_target_33.with(|rc| *rc.borrow_mut() = __rhs)
                };
                initializer_target_33.with(|rc| *rc.borrow())
            }
        }),
    ));
);
pub fn test_alias_scopes_36(parameter: i16) {
    let parameter: Value<i16> = Rc::new(RefCell::new(parameter));
    let mut p: Ptr<i16> = (parameter.as_pointer());
    let mut result: i16 = ({
        match (
            {
                {
                    p.write((-1_i32 as i16));
                    0.5_f64
                }
            },
            &mut (*parameter.borrow_mut()),
        ) {
            (__tmp_100, __tmp_101) => {
                (*__tmp_101) = (((*__tmp_101) as f64) + (__tmp_100 as f64)) as i16;
                (*__tmp_101).clone()
            }
        }
    });
    printf!(
        b"parameter %d %d\n",
        (result as i32),
        ((*parameter.borrow()) as i32)
    );
    let local: Value<i16> = Rc::new(RefCell::new(10_i16));
    let mutate: Value<FnPtr<fn() -> f64>> = Rc::new(RefCell::new(lambda!(
        {
            let local: Ptr<i16> = local.as_pointer();
        },
        || -> f64 {
            local.write((-1_i32 as i16));
            return 0.5_f64;
        }
    )));
    result = ({
        match (
            { ({ (*mutate.borrow()).call() }).clone() },
            &mut (*local.borrow_mut()),
        ) {
            (__tmp_102, __tmp_103) => {
                (*__tmp_103) = (((*__tmp_103) as f64) + (__tmp_102 as f64)) as i16;
                (*__tmp_103).clone()
            }
        }
    });
    printf!(
        b"capture %d %d\n",
        (result as i32),
        ((*local.borrow()) as i32)
    );
    printf!(
        b"initializer %u %u\n",
        initializer_result_35.with(|rc| *rc.borrow()),
        initializer_target_33.with(|rc| *rc.borrow())
    );
}
pub fn test_boxed_array_37() {
    let a: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([0_u32, 20_u32, 30_u32])));
    let mut p: Ptr<u32> = a.decay();
    let mut i: i32 = 0;
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            let __tmp_105 = a.decay().offset((*a.borrow())[(i.postfix_inc()) as usize]);
            __tmp_105
        }) {
            (__tmp_104, __tmp_105) => __tmp_105.with_mut(|__tmp_105| {
                (*__tmp_105) = (((*__tmp_105) as u32).wrapping_add((__tmp_104 as u32))) as u32;
                (*__tmp_105).clone()
            }),
        }
    });
    printf!(
        b"boxed compound %d %d %d %d\n",
        i,
        (result as i32),
        ((*a.borrow())[(0) as usize] as i32),
        ((p.read()) as i32)
    );
    (*a.borrow_mut())[(0) as usize] = 0_u32;
    i = 0;
    result = ({
        match ({ 1_u32 }, {
            let __tmp_107 = a.decay().offset((*a.borrow())[(i.postfix_inc()) as usize]);
            __tmp_107
        }) {
            (__tmp_106, __tmp_107) => __tmp_107.with_mut(|__tmp_107| {
                (*__tmp_107) = __tmp_106;
                (*__tmp_107).clone()
            }),
        }
    });
    printf!(
        b"boxed simple %d %d %d %d\n",
        i,
        (result as i32),
        ((*a.borrow())[(0) as usize] as i32),
        ((p.read()) as i32)
    );
    result = ({
        match ({ 1_u32 }, {
            let __tmp_109 = saved_38.with(|v| v.decay()).offset(
                ({
                    let __idx0 = (0) as usize;
                    saved_38.with(|rc| rc.borrow()[__idx0])
                }),
            );
            __tmp_109
        }) {
            (__tmp_108, __tmp_109) => __tmp_109.with_mut(|__tmp_109| {
                (*__tmp_109) = (((*__tmp_109) as u32).wrapping_add((__tmp_108 as u32))) as u32;
                (*__tmp_109).clone()
            }),
        }
    });
    printf!(
        b"static array %d %d\n",
        (result as i32),
        (({
            let __idx0 = (0) as usize;
            saved_38.with(|rc| rc.borrow()[__idx0])
        }) as i32)
    );
}
pub fn test_boxed_array_39() {
    let a: Value<Box<[i16]>> = Rc::new(RefCell::new(Box::new([0_i16, 20_i16, 30_i16])));
    let mut p: Ptr<i16> = a.decay();
    let mut i: i32 = 0;
    let mut result: i16 = ({
        match ({ 1 }, {
            let __tmp_111 = a.decay().offset((*a.borrow())[(i.postfix_inc()) as usize]);
            __tmp_111
        }) {
            (__tmp_110, __tmp_111) => __tmp_111.with_mut(|__tmp_111| {
                (*__tmp_111) = (((*__tmp_111) as i32) + (__tmp_110 as i32)) as i16;
                (*__tmp_111).clone()
            }),
        }
    });
    printf!(
        b"boxed compound %d %d %d %d\n",
        i,
        (result as i32),
        ((*a.borrow())[(0) as usize] as i32),
        ((p.read()) as i32)
    );
    (*a.borrow_mut())[(0) as usize] = 0_i16;
    i = 0;
    result = ({
        match ({ 1_i16 }, {
            let __tmp_113 = a.decay().offset((*a.borrow())[(i.postfix_inc()) as usize]);
            __tmp_113
        }) {
            (__tmp_112, __tmp_113) => __tmp_113.with_mut(|__tmp_113| {
                (*__tmp_113) = __tmp_112;
                (*__tmp_113).clone()
            }),
        }
    });
    printf!(
        b"boxed simple %d %d %d %d\n",
        i,
        (result as i32),
        ((*a.borrow())[(0) as usize] as i32),
        ((p.read()) as i32)
    );
    result = ({
        match ({ 1 }, {
            let __tmp_115 = saved_40.with(|v| v.decay()).offset(
                ({
                    let __idx0 = (0) as usize;
                    saved_40.with(|rc| rc.borrow()[__idx0])
                }),
            );
            __tmp_115
        }) {
            (__tmp_114, __tmp_115) => __tmp_115.with_mut(|__tmp_115| {
                (*__tmp_115) = (((*__tmp_115) as i32) + (__tmp_114 as i32)) as i16;
                (*__tmp_115).clone()
            }),
        }
    });
    printf!(
        b"static array %d %d\n",
        (result as i32),
        (({
            let __idx0 = (0) as usize;
            saved_40.with(|rc| rc.borrow()[__idx0])
        }) as i32)
    );
}
thread_local!(
    static saved_38: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([0_u32, 20_u32, 30_u32])));
);
thread_local!(
    static saved_40: Value<Box<[i16]>> = Rc::new(RefCell::new(Box::new([0_i16, 20_i16, 30_i16])));
);
thread_local!(
    pub static global_array_41: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::new([0_u32, 20_u32, 30_u32])));
);
thread_local!(
    pub static global_rows_42: Value<Box<[Box<[u32]>]>> = Rc::new(RefCell::new(Box::new([
        Box::new([0_u32, 10_u32]),
        Box::new([20_u32, 30_u32]),
    ])));
);
#[derive(Copy, Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(12)]
pub struct IndexedMember {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub value: u32,
    #[offset(8)]
    pub promoted: i16,
}
thread_local!(
    pub static global_members_43: Value<Box<[IndexedMember]>> = Rc::new(RefCell::new(Box::new([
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
    ])));
);
pub fn test_local_members_44() {
    let a: Value<Box<[IndexedMember]>> = Rc::new(RefCell::new(Box::new([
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
    ])));
    let mut p: Ptr<IndexedMember> = a.decay();
    let mut i: i32 = 0;
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            let __tmp_117 = field_ptr!(
                a.decay()
                    .offset({ (*a.borrow())[(i.postfix_inc()) as usize].key }),
                value
            );
            __tmp_117
        }) {
            (__tmp_116, __tmp_117) => __tmp_117.with_mut(|__tmp_117| {
                (*__tmp_117) = (((*__tmp_117) as u32).wrapping_add((__tmp_116 as u32))) as u32;
                (*__tmp_117).clone()
            }),
        }
    });
    printf!(
        b"member unsigned %d %u %u %u\n",
        i,
        result,
        { (*a.borrow())[(0) as usize].value },
        { (*a.borrow())[(1) as usize].value }
    );
    i = 0;
    {
        match ({ 1 }, {
            let __tmp_119 = field_ptr!(
                a.decay()
                    .offset({ (*a.borrow())[(i.postfix_inc()) as usize].key }),
                promoted
            );
            __tmp_119
        }) {
            (__tmp_118, __tmp_119) => __tmp_119.with_mut(|__tmp_119| {
                (*__tmp_119) = (((*__tmp_119) as i32) + (__tmp_118 as i32)) as i16;
            }),
        }
    };
    printf!(
        b"member promoted %d %d %d\n",
        i,
        ({ (*a.borrow())[(0) as usize].promoted } as i32),
        ({ (*a.borrow())[(1) as usize].promoted } as i32)
    );
    i = 0;
    result = ({
        match ({ 99_u32 }, {
            let __tmp_121 = field_ptr!(
                a.decay()
                    .offset({ (*a.borrow())[(i.postfix_inc()) as usize].key }),
                value
            );
            __tmp_121
        }) {
            (__tmp_120, __tmp_121) => __tmp_121.with_mut(|__tmp_121| {
                (*__tmp_121) = __tmp_120;
                (*__tmp_121).clone()
            }),
        }
    });
    printf!(
        b"member simple %d %u %u %u\n",
        i,
        result,
        { (*a.borrow())[(0) as usize].value },
        { (*a.borrow())[(1) as usize].value }
    );
    printf!(b"member alias %u\n", p.with(|__s| __s.value));
}
pub fn test_global_members_45() {
    let mut i: i32 = 0;
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            let __tmp_123 = field_ptr!(
                global_members_43.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        global_members_43.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            );
            __tmp_123
        }) {
            (__tmp_122, __tmp_123) => __tmp_123.with_mut(|__tmp_123| {
                (*__tmp_123) = (((*__tmp_123) as u32).wrapping_add((__tmp_122 as u32))) as u32;
                (*__tmp_123).clone()
            }),
        }
    });
    printf!(
        b"member unsigned %d %u %u %u\n",
        i,
        result,
        {
            ({
                let __idx0 = (0) as usize;
                global_members_43.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                global_members_43.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
    i = 0;
    {
        match ({ 1 }, {
            let __tmp_125 = field_ptr!(
                global_members_43.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        global_members_43.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                promoted
            );
            __tmp_125
        }) {
            (__tmp_124, __tmp_125) => __tmp_125.with_mut(|__tmp_125| {
                (*__tmp_125) = (((*__tmp_125) as i32) + (__tmp_124 as i32)) as i16;
            }),
        }
    };
    printf!(
        b"member promoted %d %d %d\n",
        i,
        ({
            ({
                let __idx0 = (0) as usize;
                global_members_43.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32),
        ({
            ({
                let __idx0 = (1) as usize;
                global_members_43.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32)
    );
    i = 0;
    result = ({
        match ({ 99_u32 }, {
            let __tmp_127 = field_ptr!(
                global_members_43.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        global_members_43.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            );
            __tmp_127
        }) {
            (__tmp_126, __tmp_127) => __tmp_127.with_mut(|__tmp_127| {
                (*__tmp_127) = __tmp_126;
                (*__tmp_127).clone()
            }),
        }
    });
    printf!(
        b"member simple %d %u %u %u\n",
        i,
        result,
        {
            ({
                let __idx0 = (0) as usize;
                global_members_43.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                global_members_43.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
}
pub fn test_static_members_46() {
    let mut i: i32 = 0;
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            let __tmp_129 = field_ptr!(
                a_47.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        a_47.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            );
            __tmp_129
        }) {
            (__tmp_128, __tmp_129) => __tmp_129.with_mut(|__tmp_129| {
                (*__tmp_129) = (((*__tmp_129) as u32).wrapping_add((__tmp_128 as u32))) as u32;
                (*__tmp_129).clone()
            }),
        }
    });
    printf!(
        b"member unsigned %d %u %u %u\n",
        i,
        result,
        {
            ({
                let __idx0 = (0) as usize;
                a_47.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                a_47.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
    i = 0;
    {
        match ({ 1 }, {
            let __tmp_131 = field_ptr!(
                a_47.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        a_47.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                promoted
            );
            __tmp_131
        }) {
            (__tmp_130, __tmp_131) => __tmp_131.with_mut(|__tmp_131| {
                (*__tmp_131) = (((*__tmp_131) as i32) + (__tmp_130 as i32)) as i16;
            }),
        }
    };
    printf!(
        b"member promoted %d %d %d\n",
        i,
        ({
            ({
                let __idx0 = (0) as usize;
                a_47.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32),
        ({
            ({
                let __idx0 = (1) as usize;
                a_47.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32)
    );
    i = 0;
    result = ({
        match ({ 99_u32 }, {
            let __tmp_133 = field_ptr!(
                a_47.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        a_47.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            );
            __tmp_133
        }) {
            (__tmp_132, __tmp_133) => __tmp_133.with_mut(|__tmp_133| {
                (*__tmp_133) = __tmp_132;
                (*__tmp_133).clone()
            }),
        }
    });
    printf!(
        b"member simple %d %u %u %u\n",
        i,
        result,
        {
            ({
                let __idx0 = (0) as usize;
                a_47.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                a_47.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
}
thread_local!(
    static a_47: Value<Box<[IndexedMember]>> = Rc::new(RefCell::new(Box::new([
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
    ])));
);
thread_local!(
    pub static scoped_values_48: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::new([10_u32, 20_u32])));
);
thread_local!(
    pub static scoped_pointers_49: Value<Box<[Ptr<u32>]>> = Rc::new(RefCell::new(Box::new([
        scoped_values_48.with(|v| v.decay()),
    ])));
);
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(8)]
pub struct PointerSelector {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<u32>,
}
thread_local!(
    pub static scoped_record_50: Value<PointerSelector> = Rc::new(RefCell::new(PointerSelector {
        ptr: scoped_values_48.with(|v| v.decay()),
    }));
);
pub fn test_scoped_pointer_selectors_51() {
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut a: u32 = ({
        match ({ 3_u32 }, {
            let __tmp_135 = ({
                let __idx0 = (i) as usize;
                scoped_pointers_49.with(|rc| rc.borrow()[__idx0].clone())
            })
            .offset((j) as isize);
            __tmp_135
        }) {
            (__tmp_134, __tmp_135) => __tmp_135.with_mut(|__tmp_135| {
                (*__tmp_135) = __tmp_134;
                (*__tmp_135).clone()
            }),
        }
    });
    let mut b: u32 = ({
        match ({ 4_u32 }, {
            let __tmp_137 = ({
                let __idx0 = (i) as usize;
                saved_52.with(|rc| rc.borrow()[__idx0].clone())
            })
            .offset((j) as isize);
            __tmp_137
        }) {
            (__tmp_136, __tmp_137) => __tmp_137.with_mut(|__tmp_137| {
                (*__tmp_137) = __tmp_136;
                (*__tmp_137).clone()
            }),
        }
    });
    let mut c: u32 = ({
        match ({ 5_u32 }, {
            let __tmp_139 = { (*scoped_record_50.with(Value::clone).borrow()).ptr.clone() }
                .offset((j) as isize);
            __tmp_139
        }) {
            (__tmp_138, __tmp_139) => __tmp_139.with_mut(|__tmp_139| {
                (*__tmp_139) = __tmp_138;
                (*__tmp_139).clone()
            }),
        }
    });
    let mut d: u32 = ({
        match ({ 6_u32 }, {
            let __tmp_141 =
                { (*saved_record_53.with(Value::clone).borrow()).ptr.clone() }.offset((j) as isize);
            __tmp_141
        }) {
            (__tmp_140, __tmp_141) => __tmp_141.with_mut(|__tmp_141| {
                (*__tmp_141) = __tmp_140;
                (*__tmp_141).clone()
            }),
        }
    });
    printf!(
        b"scoped pointers %u %u %u %u %u\n",
        a,
        b,
        c,
        d,
        ({
            let __idx0 = (j) as usize;
            scoped_values_48.with(|rc| rc.borrow()[__idx0])
        })
    );
}
thread_local!(
    static saved_52: Value<Box<[Ptr<u32>]>> = Rc::new(RefCell::new(Box::new([
        scoped_values_48.with(|v| v.decay())
    ])));
);
thread_local!(
    static saved_record_53: Value<PointerSelector> = Rc::new(RefCell::new(PointerSelector {
        ptr: scoped_values_48.with(|v| v.decay()),
    }));
);
pub fn test_stable_containers_54() {
    let k: Value<i32> = Rc::new(RefCell::new(1));
    let mut key: u8 = 3_u8;
    let mut buf: Vec<u8> = vec![10_u8; 2_usize];
    {
        let rhs_0 = ((buf[((*k.borrow()) as usize)] as i32) ^ (key as i32)) as u8;
        buf[((*k.borrow()) as usize)] = rhs_0
    };
    let a: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[u32]>::from([10_u32, 20_u32])));
    {
        let rhs_0 = ({ (*a.borrow())[((*k.borrow()) as usize)] }).wrapping_add((1_u32 as u32));
        (*a.borrow_mut())[((*k.borrow()) as usize)] = rhs_0
    };
    let mut s: Vec<i8> = {
        let mut __bytes = Ptr::<i8>::from_string_literal(b"ab").to_c_bytes();
        __bytes.push(0);
        __bytes
    };
    {
        let rhs_0 = ((s[((*k.borrow()) as usize)] as i32) + 1) as i8;
        s[((*k.borrow()) as usize)] = rhs_0
    };
    let mut owner: Counts_55 = Counts_55 {
        counts: Vec::from([10_u32, 20_u32]),
    };
    {
        let rhs_0 = (owner.counts[((*k.borrow()) as usize)]).wrapping_add((1_u32 as u32));
        owner.counts[((*k.borrow()) as usize)] = rhs_0
    };
    let v: Value<Vec<i32>> = Rc::new(RefCell::new(vec![10; 2_usize]));
    let vector_values: Value<Vec<u32>> = Rc::new(RefCell::new(vec![10_u32; 2_usize]));
    let vr: Ptr<Vec<u32>> = vector_values.as_pointer();
    {
        let rhs_0 = (index!(vr, ((*k.borrow()) as usize)).read()).wrapping_add((1_u32 as u32));
        index!(vr, ((*k.borrow()) as usize)).write(rhs_0)
    };
    let mut ps: Vec<Pair_56> = vec![(Pair_56 { u: 10_u32, f: 20 }); 2_usize];
    {
        let rhs_0 = (ps[((*k.borrow()) as usize)].u).wrapping_add((1_u32 as u32));
        ps[((*k.borrow()) as usize)].u = rhs_0
    };
    let mut compound: i32 = ({
        (*v.borrow_mut())[((*k.borrow()) as usize)] += 1;
        { (*v.borrow())[((*k.borrow()) as usize)] }
    });
    let mut simple: i32 = ({
        (*v.borrow_mut())[((*k.borrow()) as usize)] = 2;
        { (*v.borrow())[((*k.borrow()) as usize)] }
    });
    let mut member: i32 = ({
        ps[((*k.borrow()) as usize)].f = 4;
        ps[((*k.borrow()) as usize)].f
    });
    let g: Value<Vec<Vec<i32>>> = Rc::new(RefCell::new(vec![vec![10; 2_usize]; 2_usize]));
    let mut nested: i32 = ({
        index!(
            elem!(g.decay(), ((*k.borrow()) as usize)),
            ((*k.borrow()) as usize)
        )
        .write(5);
        (index!(
            elem!(g.decay(), ((*k.borrow()) as usize)),
            ((*k.borrow()) as usize)
        )
        .read())
    });
    let row: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([10_u32, 20_u32])));
    let pointers: Value<Box<[Ptr<u32>]>> =
        Rc::new(RefCell::new(Box::new([row.decay(), row.decay()])));
    let mut rows: Ptr<Ptr<u32>> = pointers.decay();
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut indirect: u32 = ({
        elem!((elem!(rows, i).read()), j).write(3_u32);
        (elem!((elem!(rows, i).read()), j).read())
    });
    printf!(
        b"containers %u %u %d %u %u %u %d %d %d %d %u\n",
        (buf[((*k.borrow()) as usize)] as u32),
        { (*a.borrow())[((*k.borrow()) as usize)] },
        (s[((*k.borrow()) as usize)] as i32),
        owner.counts[((*k.borrow()) as usize)],
        (index!(vr, ((*k.borrow()) as usize)).read()),
        ps[((*k.borrow()) as usize)].u,
        compound,
        simple,
        member,
        nested,
        indirect
    );
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(v.decay().begin()));
    let mut iterator_value: u32 = (({
        match ({ 1_u32 }, &({ (*it.borrow()).iter_deref() })) {
            (__tmp_142, __tmp_143) => __tmp_143.with_mut(|__tmp_143| {
                (*__tmp_143) = (((*__tmp_143) as u32).wrapping_add((__tmp_142 as u32))) as i32;
                (*__tmp_143).clone()
            }),
        }
    }) as u32);
    let m: Value<Map<i32, (Value<i32>, Value<u32>)>> = Rc::new(RefCell::new(Map::new()));
    ({ (*m.borrow_mut()).subscript(k.as_pointer(), || 0_u32) }).write(10_u32);
    let mut mapped_value: u32 = ({
        match (
            { 1_u32 },
            &({ (*m.borrow_mut()).subscript(k.as_pointer(), || 0_u32) }),
        ) {
            (__tmp_144, __tmp_145) => __tmp_145.with_mut(|__tmp_145| {
                (*__tmp_145) = (((*__tmp_145) as u32).wrapping_add((__tmp_144 as u32))) as u32;
                (*__tmp_145).clone()
            }),
        }
    });
    printf!(b"nonflat values %u %u\n", iterator_value, mapped_value);
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, MoveCtor, MoveAssign, Default)]
#[byte_size(24)]
pub struct Counts_55 {
    #[offset(0)]
    #[byte_size(24)]
    pub counts: Vec<u32>,
}
impl Counts_55 {
    pub fn move_from(_a0: Ptr<Counts_55>) -> Self {
        Self {
            counts: field!(_a0, counts).with_mut(std::mem::take),
        }
    }
}
#[derive(Copy, Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(8)]
pub struct Pair_56 {
    #[offset(0)]
    pub u: u32,
    #[offset(4)]
    pub f: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_stable_containers_54() });
    ({ test_scoped_pointer_selectors_51() });
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([10, 20])));
    let mut index: i32 = 1;
    let mut value: i32 = ({
        (*a.borrow_mut())[(index) as usize] = 99;
        (*a.borrow())[(index) as usize]
    });
    printf!(
        b"stable index %d %d %d %d\n",
        index,
        value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    value = ({
        (*a.borrow_mut())[(index - 1) as usize] = 42;
        (*a.borrow())[(index - 1) as usize]
    });
    printf!(
        b"stable arithmetic %d %d %d\n",
        value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    let mut selector: Index_57 = Index_57 { value: 1 };
    value = ({
        (*a.borrow_mut())[(selector.value) as usize] = 88;
        (*a.borrow())[(selector.value) as usize]
    });
    let rows: Value<Box<[Box<[i32]>]>> =
        Rc::new(RefCell::new(Box::new([Box::new([1, 2]), Box::new([3, 4])])));
    let mut row_value: i32 = ({
        (*rows.borrow_mut())[(index) as usize][(index) as usize] = 55;
        (*rows.borrow())[(index) as usize][(index) as usize]
    });
    printf!(
        b"stable composite %d %d %d\n",
        value,
        (*a.borrow())[(1) as usize],
        row_value
    );
    let alias: Ptr<i32> = a.decay().offset(0);
    alias.write(0);
    let __rhs = ({
        match ({ 1 }, {
            let __tmp_147 = a.decay().offset((alias.read()));
            __tmp_147
        }) {
            (__tmp_146, __tmp_147) => __tmp_147.with_mut(|__tmp_147| {
                (*__tmp_147) = __tmp_146;
                (*__tmp_147).clone()
            }),
        }
    });
    value = __rhs;
    printf!(
        b"aliased index %d %d %d\n",
        value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    let mut pointer: Ptr<i32> = a.decay();
    let reference: Ptr<i32> = a.decay();
    let __rhs = ({
        elem!(pointer, index).write(66);
        (elem!(pointer, index).read())
    });
    value = __rhs;
    let mut reference_value: i32 = ({
        elem!(reference, index).write(77);
        (elem!(reference, index).read())
    });
    let mut deref_value: i32 = ({
        pointer.write(55);
        (pointer.read())
    });
    printf!(
        b"stable indirect %d %d %d %d %d\n",
        value,
        reference_value,
        deref_value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    let mut indices: [i32; 2] = [1, 0];
    let __rhs = ({
        elem!(pointer, selector.value).write(55);
        (elem!(pointer, selector.value).read())
    });
    value = __rhs;
    reference_value = ({
        elem!(reference, indices[(0) as usize]).write(44);
        (elem!(reference, indices[(0) as usize]).read())
    });
    let __rhs = ({
        (pointer.offset((selector.value) as isize)).write(33);
        ((pointer.offset((selector.value) as isize)).read())
    });
    deref_value = __rhs;
    printf!(
        b"aggregate selectors %d %d %d %d\n",
        value,
        reference_value,
        deref_value,
        (*a.borrow())[(1) as usize]
    );
    let mut owner: Owner_58 = Owner_58 {
        values: Box::new([0, 20]),
        index: 0,
    };
    value = ({
        match (
            { 1 },
            &mut (owner.values[(owner.values[(0) as usize]) as usize]),
        ) {
            (__tmp_148, __tmp_149) => {
                (*__tmp_149) = __tmp_148;
                (*__tmp_149).clone()
            }
        }
    });
    reference_value = ({
        owner.values[(owner.index) as usize] = 11;
        owner.values[(owner.index) as usize]
    });
    printf!(
        b"owner selectors %d %d %d %d\n",
        value,
        reference_value,
        owner.values[(0) as usize],
        owner.values[(1) as usize]
    );
    let alias_selector: Value<Index_57> = Rc::new(RefCell::new(Index_57 { value: 0 }));
    let mut member_alias: Ptr<i32> = (field_ptr!(alias_selector.as_pointer(), value));
    let __rhs = ({
        match ({ 1 }, {
            let __tmp_151 = member_alias.offset(({ (*alias_selector.borrow()).value }) as isize);
            __tmp_151
        }) {
            (__tmp_150, __tmp_151) => __tmp_151.with_mut(|__tmp_151| {
                (*__tmp_151) = __tmp_150;
                (*__tmp_151).clone()
            }),
        }
    });
    value = __rhs;
    printf!(b"member alias %d %d\n", value, {
        (*alias_selector.borrow()).value
    });
    let self_index: Value<i32> = Rc::new(RefCell::new(0));
    let mut self_: Ptr<i32> = (self_index.as_pointer());
    let __rhs = ({
        match ({ 1 }, {
            let __tmp_153 = self_.offset((*self_index.borrow()) as isize);
            __tmp_153
        }) {
            (__tmp_152, __tmp_153) => __tmp_153.with_mut(|__tmp_153| {
                (*__tmp_153) = __tmp_152;
                (*__tmp_153).clone()
            }),
        }
    });
    value = __rhs;
    printf!(b"aliased indirect %d %d\n", value, (*self_index.borrow()));
    let captured_index: Value<i32> = Rc::new(RefCell::new(0));
    let captured_pointer: Value<Ptr<i32>> = Rc::new(RefCell::new((captured_index.as_pointer())));
    let assign_captured: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let captured_pointer: Ptr<Ptr<i32>> = captured_pointer.as_pointer();
            let captured_index: Ptr<i32> = captured_index.as_pointer();
        },
        || -> i32 {
            return ({
                match ({ 10000 }, {
                    let __tmp_155 =
                        (captured_pointer.read()).offset((captured_index.read()) as isize);
                    __tmp_155
                }) {
                    (__tmp_154, __tmp_155) => __tmp_155.with_mut(|__tmp_155| {
                        (*__tmp_155) = __tmp_154;
                        (*__tmp_155).clone()
                    }),
                }
            });
        }
    )));
    value = ({ (*assign_captured.borrow()).call() }).clone();
    printf!(
        b"captured indirect %d %d\n",
        value,
        (*captured_index.borrow())
    );
    ({ test_local_members_44() });
    ({ test_global_members_45() });
    ({ test_static_members_46() });
    ({ test_reference_members_5() });
    ({ test_reference_members_7() });
    ({ test_reference_pointer_9() });
    ({ test_reference_subfields_11() });
    ({ test_reference_subfields_14() });
    ({ test_captured_alias_17() });
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_comma_3() });
    ({ test_comma_4() });
    let values: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([10_u32, 20_u32])));
    let ref_: Ptr<u32> = values.decay();
    let mut i: i32 = 0;
    let mut result: u32 = ({
        match (
            { 5_u32 },
            &(elem!(
                {
                    i.prefix_inc();
                    (ref_).clone()
                },
                0
            )),
        ) {
            (__tmp_156, __tmp_157) => __tmp_157.with_mut(|__tmp_157| {
                (*__tmp_157) = (((*__tmp_157) as u32).wrapping_add((__tmp_156 as u32))) as u32;
                (*__tmp_157).clone()
            }),
        }
    });
    printf!(
        b"array reference %d %u %u\n",
        i,
        result,
        (*values.borrow())[(0) as usize]
    );
    ({ test_borrows_25() });
    ({ test_binding_31() });
    ({ test_alias_scopes_36(10_i16) });
    ({ test_boxed_array_37() });
    ({ test_boxed_array_39() });
    let mut global_result: u32 = ({
        match ({ 1_u32 }, {
            let __tmp_159 = global_array_41.with(|v| v.decay()).offset(
                ({
                    let __idx0 = (0) as usize;
                    global_array_41.with(|rc| rc.borrow()[__idx0])
                }),
            );
            __tmp_159
        }) {
            (__tmp_158, __tmp_159) => __tmp_159.with_mut(|__tmp_159| {
                (*__tmp_159) = (((*__tmp_159) as u32).wrapping_add((__tmp_158 as u32))) as u32;
                (*__tmp_159).clone()
            }),
        }
    });
    printf!(
        b"global array %u %u\n",
        global_result,
        ({
            let __idx0 = (0) as usize;
            global_array_41.with(|rc| rc.borrow()[__idx0])
        })
    );
    i = 0;
    result = ({
        match ({ 1_u32 }, {
            let __tmp_161 = global_rows_42
                .with(|v| v.decay())
                .offset(
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        let __idx1 = (0) as usize;
                        global_rows_42.with(|rc| rc.borrow()[__idx0][__idx1])
                    }),
                )
                .decay()
                .offset(0);
            __tmp_161
        }) {
            (__tmp_160, __tmp_161) => __tmp_161.with_mut(|__tmp_161| {
                (*__tmp_161) = (((*__tmp_161) as u32).wrapping_add((__tmp_160 as u32))) as u32;
                (*__tmp_161).clone()
            }),
        }
    });
    printf!(
        b"nested array %d %u %u %u\n",
        i,
        result,
        ({
            let __idx0 = (0) as usize;
            let __idx1 = (0) as usize;
            global_rows_42.with(|rc| rc.borrow()[__idx0][__idx1])
        }),
        ({
            let __idx0 = (1) as usize;
            let __idx1 = (0) as usize;
            global_rows_42.with(|rc| rc.borrow()[__idx0][__idx1])
        })
    );
    return 0;
}
#[derive(Copy, Clone, Record, ByteRepr, VaArg, FnPtrArg, Default)]
#[byte_size(4)]
pub struct Index_57 {
    #[offset(0)]
    pub value: i32,
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg)]
#[byte_size(12)]
pub struct Owner_58 {
    #[offset(0)]
    #[byte_size(8)]
    pub values: Box<[i32]>,
    #[offset(8)]
    pub index: i32,
}
impl Default for Owner_58 {
    fn default() -> Self {
        {
            Owner_58 {
                values: (0..2).map(|_| 0_i32).collect::<Box<[i32]>>(),
                index: 0_i32,
            }
        }
    }
}
pub trait Counts_55Impl {
    fn move_assign(&self, _a0: Ptr<Counts_55>) -> Ptr<Counts_55>;
}
impl Counts_55Impl for Ptr<Counts_55> {
    fn move_assign(&self, _a0: Ptr<Counts_55>) -> Ptr<Counts_55> {
        field!((*self), counts).with_mut(|__b0| {
            (*__b0) = field!(_a0, counts).with_mut(std::mem::take);
        });
        return (*self).clone();
    }
}
pub trait IndexedBindingImpl {
    fn get_1_0(&self) -> Ptr<u32>;
}
impl IndexedBindingImpl for Ptr<IndexedBinding> {
    fn get_1_0(&self) -> Ptr<u32> {
        return selected_values_30.with(|v| v.decay()).offset(
            ({
                let __idx0 = (0) as usize;
                selected_values_30.with(|rc| rc.borrow()[__idx0])
            }),
        );
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = global_18.with(|_| ());
    let _ = global_record_21.with(|_| ());
    let _ = targets_23.with(|_| ());
    let _ = cursor_24.with(|_| ());
    let _ = selected_values_30.with(|_| ());
    let _ = initializer_target_33.with(|_| ());
    let _ = initializer_result_35.with(|_| ());
    let _ = global_array_41.with(|_| ());
    let _ = global_rows_42.with(|_| ());
    let _ = global_members_43.with(|_| ());
    let _ = scoped_values_48.with(|_| ());
    let _ = scoped_pointers_49.with(|_| ());
    let _ = scoped_record_50.with(|_| ());
}
