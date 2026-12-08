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
    let i: Value<i32> = Rc::new(RefCell::new(0));
    {
        match (
            { 5_u32 },
            &mut (a[({
                let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (i.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }) as usize]),
        ) {
            (__tmp_0, __tmp_1) => {
                (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
            }
        }
    };
    printf!(
        b"void %d %d %d\n",
        (*i.borrow()),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    (*i.borrow_mut()) = 0;
    let mut sum: u32 = ({
        match (
            { 2_u32 },
            &mut (a[({
                let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (i.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }) as usize]),
        ) {
            (__tmp_2, __tmp_3) => {
                (*__tmp_3) = (*__tmp_3).wrapping_add(__tmp_2);
                (*__tmp_3)
            }
        }
    });
    printf!(
        b"compound %d %d %d %d\n",
        (*i.borrow()),
        (sum as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    (*i.borrow_mut()) = 0;
    let mut assigned: u32 = ({
        match (
            { 99_u32 },
            &mut (a[({
                let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (i.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }) as usize]),
        ) {
            (__tmp_4, __tmp_5) => {
                (*__tmp_5) = __tmp_4;
                (*__tmp_5)
            }
        }
    });
    printf!(
        b"simple %d %d %d %d\n",
        (*i.borrow()),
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
    (*i.borrow_mut()) = 0;
    {
        let __tmp_6 = {
            (*i.borrow_mut()) = 1;
            5_u32
        };
        a[(*i.borrow()) as usize] = { a[(*i.borrow()) as usize].wrapping_add(__tmp_6) }
    };
    printf!(
        b"rhs target %d %d %d\n",
        (*i.borrow()),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    a[(0) as usize] = 0_u32;
    let mut selected: u32 = ({
        match ({ 1_u32 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_7, __tmp_8) => {
                (*__tmp_8) = (*__tmp_8).wrapping_add(__tmp_7);
                (*__tmp_8)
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
            (__tmp_9, __tmp_10) => {
                (*__tmp_10) = __tmp_9;
                (*__tmp_10)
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
    let i: Value<i32> = Rc::new(RefCell::new(0));
    {
        match (
            { 5 },
            &mut (a[({
                let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (i.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }) as usize]),
        ) {
            (__tmp_11, __tmp_12) => {
                (*__tmp_12) = (((*__tmp_12) as i32) + __tmp_11) as i16;
            }
        }
    };
    printf!(
        b"void %d %d %d\n",
        (*i.borrow()),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    (*i.borrow_mut()) = 0;
    let mut sum: i16 = ({
        match (
            { 2 },
            &mut (a[({
                let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (i.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }) as usize]),
        ) {
            (__tmp_13, __tmp_14) => {
                (*__tmp_14) = (((*__tmp_14) as i32) + __tmp_13) as i16;
                (*__tmp_14)
            }
        }
    });
    printf!(
        b"compound %d %d %d %d\n",
        (*i.borrow()),
        (sum as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    (*i.borrow_mut()) = 0;
    let mut assigned: i16 = ({
        match (
            { 99_i16 },
            &mut (a[({
                let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (i.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }) as usize]),
        ) {
            (__tmp_15, __tmp_16) => {
                (*__tmp_16) = __tmp_15;
                (*__tmp_16)
            }
        }
    });
    printf!(
        b"simple %d %d %d %d\n",
        (*i.borrow()),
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
    (*i.borrow_mut()) = 0;
    {
        let __tmp_17 = ({
            (*i.borrow_mut()) = 1;
            5_i16
        } as i32);
        a[(*i.borrow()) as usize] = { ((a[(*i.borrow()) as usize] as i32) + __tmp_17) as i16 }
    };
    printf!(
        b"rhs target %d %d %d\n",
        (*i.borrow()),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    a[(0) as usize] = 0_i16;
    let mut selected: i16 = ({
        match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_18, __tmp_19) => {
                (*__tmp_19) = (((*__tmp_19) as i32) + __tmp_18) as i16;
                (*__tmp_19)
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
            (__tmp_20, __tmp_21) => {
                (*__tmp_21) = __tmp_20;
                (*__tmp_21)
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
    let i: Value<i32> = Rc::new(RefCell::new(0));
    a[({
        let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PostfixIncrement::postfix_increment(
            Ptr::clone(&__v.as_pointer()),
            (i.as_pointer()).bind_lvalue(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }) as usize] += 5;
    printf!(
        b"void %d %d %d\n",
        (*i.borrow()),
        a[(0) as usize],
        a[(1) as usize]
    );
    (*i.borrow_mut()) = 0;
    let mut sum: i32 = ({
        match (
            { 2 },
            &mut (a[({
                let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (i.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }) as usize]),
        ) {
            (__tmp_22, __tmp_23) => {
                (*__tmp_23) = (*__tmp_23) + __tmp_22;
                (*__tmp_23)
            }
        }
    });
    printf!(
        b"compound %d %d %d %d\n",
        (*i.borrow()),
        sum,
        a[(0) as usize],
        a[(1) as usize]
    );
    (*i.borrow_mut()) = 0;
    let mut assigned: i32 = ({
        match (
            { 99 },
            &mut (a[({
                let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (i.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }) as usize]),
        ) {
            (__tmp_24, __tmp_25) => {
                (*__tmp_25) = __tmp_24;
                (*__tmp_25)
            }
        }
    });
    printf!(
        b"simple %d %d %d %d\n",
        (*i.borrow()),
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
    (*i.borrow_mut()) = 0;
    let __rhs = {
        (*i.borrow_mut()) = 1;
        5
    };
    a[(*i.borrow()) as usize] += __rhs;
    printf!(
        b"rhs target %d %d %d\n",
        (*i.borrow()),
        a[(0) as usize],
        a[(1) as usize]
    );
    a[(0) as usize] = 0;
    let mut selected: i32 = ({
        match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_26, __tmp_27) => {
                (*__tmp_27) = (*__tmp_27) + __tmp_26;
                (*__tmp_27)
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
            (__tmp_28, __tmp_29) => {
                (*__tmp_29) = __tmp_28;
                (*__tmp_29)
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
    let i: Value<i32> = Rc::new(RefCell::new(0));
    {
        match ({ 5_u32 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                x.as_pointer()
            }
        }) {
            (__tmp_30, __tmp_31) => __tmp_31.with_mut(|__tmp_31| {
                (*__tmp_31) = (*__tmp_31).wrapping_add(__tmp_30);
            }),
        }
    };
    printf!(
        b"direct void %d %d\n",
        (*i.borrow()),
        ((*x.borrow()) as i32)
    );
    let mut result: u32 = ({
        match ({ 2_u32 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                x.as_pointer()
            }
        }) {
            (__tmp_32, __tmp_33) => __tmp_33.with_mut(|__tmp_33| {
                (*__tmp_33) = (*__tmp_33).wrapping_add(__tmp_32);
                (*__tmp_33)
            }),
        }
    });
    printf!(
        b"direct compound %d %d %d\n",
        (*i.borrow()),
        (result as i32),
        ((*x.borrow()) as i32)
    );
    result = ({
        match ({ 99_u32 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                x.as_pointer()
            }
        }) {
            (__tmp_34, __tmp_35) => __tmp_35.with_mut(|__tmp_35| {
                (*__tmp_35) = __tmp_34;
                (*__tmp_35)
            }),
        }
    });
    printf!(
        b"direct simple %d %d %d\n",
        (*i.borrow()),
        (result as i32),
        ((*x.borrow()) as i32)
    );
    let mut p: Ptr<u32> = (x.as_pointer());
    {
        match ({ 5_u32 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                (p).clone()
            }
        }) {
            (__tmp_36, __tmp_37) => __tmp_37.with_mut(|__tmp_37| {
                (*__tmp_37) = (*__tmp_37).wrapping_add(__tmp_36);
            }),
        }
    };
    printf!(b"indirect void %d %d\n", (*i.borrow()), ((p.read()) as i32));
    result = ({
        match ({ 2_u32 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                (p).clone()
            }
        }) {
            (__tmp_38, __tmp_39) => __tmp_39.with_mut(|__tmp_39| {
                (*__tmp_39) = (*__tmp_39).wrapping_add(__tmp_38);
                (*__tmp_39)
            }),
        }
    });
    printf!(
        b"indirect compound %d %d %d\n",
        (*i.borrow()),
        (result as i32),
        ((p.read()) as i32)
    );
    result = ({
        match ({ 99_u32 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                (p).clone()
            }
        }) {
            (__tmp_40, __tmp_41) => __tmp_41.with_mut(|__tmp_41| {
                (*__tmp_41) = __tmp_40;
                (*__tmp_41)
            }),
        }
    });
    printf!(
        b"indirect simple %d %d %d\n",
        (*i.borrow()),
        (result as i32),
        ((p.read()) as i32)
    );
}
pub fn test_comma_4() {
    let x: Value<i16> = Rc::new(RefCell::new(10_i16));
    let i: Value<i32> = Rc::new(RefCell::new(0));
    {
        match ({ 5 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                x.as_pointer()
            }
        }) {
            (__tmp_42, __tmp_43) => __tmp_43.with_mut(|__tmp_43| {
                (*__tmp_43) = (((*__tmp_43) as i32) + __tmp_42) as i16;
            }),
        }
    };
    printf!(
        b"direct void %d %d\n",
        (*i.borrow()),
        ((*x.borrow()) as i32)
    );
    let mut result: i16 = ({
        match ({ 2 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                x.as_pointer()
            }
        }) {
            (__tmp_44, __tmp_45) => __tmp_45.with_mut(|__tmp_45| {
                (*__tmp_45) = (((*__tmp_45) as i32) + __tmp_44) as i16;
                (*__tmp_45)
            }),
        }
    });
    printf!(
        b"direct compound %d %d %d\n",
        (*i.borrow()),
        (result as i32),
        ((*x.borrow()) as i32)
    );
    result = ({
        match ({ 99_i16 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                x.as_pointer()
            }
        }) {
            (__tmp_46, __tmp_47) => __tmp_47.with_mut(|__tmp_47| {
                (*__tmp_47) = __tmp_46;
                (*__tmp_47)
            }),
        }
    });
    printf!(
        b"direct simple %d %d %d\n",
        (*i.borrow()),
        (result as i32),
        ((*x.borrow()) as i32)
    );
    let mut p: Ptr<i16> = (x.as_pointer());
    {
        match ({ 5 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                (p).clone()
            }
        }) {
            (__tmp_48, __tmp_49) => __tmp_49.with_mut(|__tmp_49| {
                (*__tmp_49) = (((*__tmp_49) as i32) + __tmp_48) as i16;
            }),
        }
    };
    printf!(b"indirect void %d %d\n", (*i.borrow()), ((p.read()) as i32));
    result = ({
        match ({ 2 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                (p).clone()
            }
        }) {
            (__tmp_50, __tmp_51) => __tmp_51.with_mut(|__tmp_51| {
                (*__tmp_51) = (((*__tmp_51) as i32) + __tmp_50) as i16;
                (*__tmp_51)
            }),
        }
    });
    printf!(
        b"indirect compound %d %d %d\n",
        (*i.borrow()),
        (result as i32),
        ((p.read()) as i32)
    );
    result = ({
        match ({ 99_i16 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                (p).clone()
            }
        }) {
            (__tmp_52, __tmp_53) => __tmp_53.with_mut(|__tmp_53| {
                (*__tmp_53) = __tmp_52;
                (*__tmp_53)
            }),
        }
    });
    printf!(
        b"indirect simple %d %d %d\n",
        (*i.borrow()),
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
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write({ (a[(*index.borrow()) as usize].value.read()).wrapping_add(1_u32) })
    };
    printf!(
        b"reference void %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    let mut result: u32 = ({
        match ({ 1_u32 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_54, __tmp_55) => __tmp_55.with_mut(|__tmp_55| {
                (*__tmp_55) = (*__tmp_55).wrapping_add(__tmp_54);
                (*__tmp_55)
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
    result = ({
        match ({ 1_u32 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_56, __tmp_57) => __tmp_57.with_mut(|__tmp_57| {
                (*__tmp_57) = __tmp_56;
                (*__tmp_57)
            }),
        }
    });
    printf!(
        b"reference simple %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    result = ({
        match (
            { 1_u32 },
            &(a[({
                let __v: Value<u32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (index.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }) as usize]
                .value),
        ) {
            (__tmp_58, __tmp_59) => __tmp_59.with_mut(|__tmp_59| {
                (*__tmp_59) = (*__tmp_59).wrapping_add(__tmp_58);
                (*__tmp_59)
            }),
        }
    });
    printf!(
        b"reference effect %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    result = ({
        match (
            {
                {
                    (*index.borrow_mut()) = 1_u32;
                    2_u32
                }
            },
            { (a[(*index.borrow()) as usize].value).clone() },
        ) {
            (__tmp_60, __tmp_61) => __tmp_61.with_mut(|__tmp_61| {
                (*__tmp_61) = (*__tmp_61).wrapping_add(__tmp_60);
                (*__tmp_61)
            }),
        }
    });
    printf!(
        b"reference rhs %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write(1_u32)
    };
    printf!(
        b"reference void simple %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32)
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
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write({ (((a[(*index.borrow()) as usize].value.read()) as i32) + 1) as i16 })
    };
    printf!(
        b"reference void %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    let mut result: i16 = ({
        match ({ 1 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_62, __tmp_63) => __tmp_63.with_mut(|__tmp_63| {
                (*__tmp_63) = (((*__tmp_63) as i32) + __tmp_62) as i16;
                (*__tmp_63)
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
    result = ({
        match ({ 1_i16 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_64, __tmp_65) => __tmp_65.with_mut(|__tmp_65| {
                (*__tmp_65) = __tmp_64;
                (*__tmp_65)
            }),
        }
    });
    printf!(
        b"reference simple %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    result = ({
        match (
            { 1 },
            &(a[({
                let __v: Value<i16> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (index.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }) as usize]
                .value),
        ) {
            (__tmp_66, __tmp_67) => __tmp_67.with_mut(|__tmp_67| {
                (*__tmp_67) = (((*__tmp_67) as i32) + __tmp_66) as i16;
                (*__tmp_67)
            }),
        }
    });
    printf!(
        b"reference effect %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    result = ({
        match (
            {
                ({
                    (*index.borrow_mut()) = 1_i16;
                    2_i16
                } as i32)
            },
            { (a[(*index.borrow()) as usize].value).clone() },
        ) {
            (__tmp_68, __tmp_69) => __tmp_69.with_mut(|__tmp_69| {
                (*__tmp_69) = (((*__tmp_69) as i32) + __tmp_68) as i16;
                (*__tmp_69)
            }),
        }
    });
    printf!(
        b"reference rhs %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write(1_i16)
    };
    printf!(
        b"reference void simple %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32)
    );
}
pub fn test_reference_members_9() {
    let index: Value<i32> = Rc::new(RefCell::new(0));
    let other: Value<i32> = Rc::new(RefCell::new(77));
    let mut a: [Slot_10; 2] = [
        Slot_10 {
            value: index.as_pointer(),
        },
        Slot_10 {
            value: other.as_pointer(),
        },
    ];
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.with_mut(|__v| *__v = *__v + 1)
    };
    printf!(
        b"reference void %d %d\n",
        (*index.borrow()),
        (*other.borrow())
    );
    (*index.borrow_mut()) = 0;
    let mut result: i32 = ({
        match ({ 1 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_70, __tmp_71) => __tmp_71.with_mut(|__tmp_71| {
                (*__tmp_71) = (*__tmp_71) + __tmp_70;
                (*__tmp_71)
            }),
        }
    });
    printf!(
        b"reference compound %d %d %d\n",
        (*index.borrow()),
        (*other.borrow()),
        result
    );
    (*index.borrow_mut()) = 0;
    result = ({
        match ({ 1 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_72, __tmp_73) => __tmp_73.with_mut(|__tmp_73| {
                (*__tmp_73) = __tmp_72;
                (*__tmp_73)
            }),
        }
    });
    printf!(
        b"reference simple %d %d %d\n",
        (*index.borrow()),
        (*other.borrow()),
        result
    );
    (*index.borrow_mut()) = 0;
    result = ({
        match (
            { 1 },
            &(a[({
                let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (index.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }) as usize]
                .value),
        ) {
            (__tmp_74, __tmp_75) => __tmp_75.with_mut(|__tmp_75| {
                (*__tmp_75) = (*__tmp_75) + __tmp_74;
                (*__tmp_75)
            }),
        }
    });
    printf!(
        b"reference effect %d %d %d\n",
        (*index.borrow()),
        (*other.borrow()),
        result
    );
    (*index.borrow_mut()) = 0;
    result = ({
        match (
            {
                {
                    (*index.borrow_mut()) = 1;
                    2
                }
            },
            { (a[(*index.borrow()) as usize].value).clone() },
        ) {
            (__tmp_76, __tmp_77) => __tmp_77.with_mut(|__tmp_77| {
                (*__tmp_77) = (*__tmp_77) + __tmp_76;
                (*__tmp_77)
            }),
        }
    });
    printf!(
        b"reference rhs %d %d %d\n",
        (*index.borrow()),
        (*other.borrow()),
        result
    );
    (*index.borrow_mut()) = 0;
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write(1)
    };
    printf!(
        b"reference void simple %d %d\n",
        (*index.borrow()),
        (*other.borrow())
    );
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Slot_6 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<u32>,
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Slot_8 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<i16>,
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Slot_10 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
pub fn test_pointer_elements_11() {
    let index: Value<i32> = Rc::new(RefCell::new(0));
    let mut ptrs: [Ptr<i32>; 2] = [(index.as_pointer()), (index.as_pointer())];
    {
        let __place = &ptrs[(*index.borrow()) as usize];
        __place.write(1)
    };
    {
        let __place = &ptrs[(*index.borrow()) as usize];
        __place.with_mut(|__v| *__v = *__v - 1)
    };
    let mut result: i32 = ({
        match ({ 1 }, { (ptrs[(*index.borrow()) as usize]).clone() }) {
            (__tmp_78, __tmp_79) => __tmp_79.with_mut(|__tmp_79| {
                (*__tmp_79) = __tmp_78;
                (*__tmp_79)
            }),
        }
    });
    printf!(b"pointer elements %d %d\n", (*index.borrow()), result);
    let mut self_: Ptr<i32> = (index.as_pointer());
    {
        let __place = elem!(self_, ((*index.borrow()) - 1));
        __place.write(0)
    };
    {
        let __place = elem!(self_, (*index.borrow()));
        __place.with_mut(|__v| *__v = *__v + 2)
    };
    let holder: Value<Holder_12> = Rc::new(RefCell::new(Holder_12 {
        p: (index.as_pointer()),
    }));
    let mut h: Ptr<Holder_12> = (holder.as_pointer());
    {
        let __place = elem!(h.with(|__s| __s.p.clone()), ((*index.borrow()) - 2));
        __place.write(3)
    };
    printf!(b"pointer offsets %d\n", (*index.borrow()));
    PrefixIncrement::prefix_increment(
        ({ (ptrs[((*index.borrow()) - 3) as usize]).clone() }).bind_lvalue(),
    );
    PrefixIncrement::prefix_increment(
        ({ (ptrs[((*index.borrow()) - 4) as usize]).clone() }).bind_lvalue(),
    );
    PrefixDecrement::prefix_decrement(
        ({ self_.offset(((*index.borrow()) - 5) as isize) }).bind_lvalue(),
    );
    let mut value: i32 = (PrefixIncrement::prefix_increment(
        ({ self_.offset(((*index.borrow()) - 4) as isize) }).bind_lvalue(),
    )
    .as_pointer()
    .read());
    printf!(b"pointer increments %d %d\n", (*index.borrow()), value);
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Holder_12 {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
pub fn test_reference_pointer_13() {
    let p: Value<Ptr<Node_14>> = Rc::new(RefCell::new(Ptr::<Node_14>::null()));
    let q: Value<Ptr<Node_14>> = Rc::new(RefCell::new(Ptr::<Node_14>::null()));
    let first: Value<Node_14> = Rc::new(RefCell::new(Node_14 {
        link: p.as_pointer(),
    }));
    let second: Value<Node_14> = Rc::new(RefCell::new(Node_14 {
        link: q.as_pointer(),
    }));
    (*p.borrow_mut()) = (first.as_pointer());
    (*q.borrow_mut()) = (first.as_pointer());
    let mut result: Ptr<Node_14> = ({
        match ({ (second.as_pointer()) }, {
            ((*p.borrow()).with(|__s| __s.link.clone())).clone()
        }) {
            (__tmp_80, __tmp_81) => __tmp_81.with_mut(|__tmp_81| {
                (*__tmp_81) = __tmp_80;
                (*__tmp_81).clone()
            }),
        }
    });
    printf!(
        b"reference pointer %d %d\n",
        (({ (*p.borrow()).clone() } == { (second.as_pointer()) }) as i32),
        (({ (result).clone() } == { (second.as_pointer()) }) as i32)
    );
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Node_14 {
    #[offset(0)]
    #[byte_size(8)]
    pub link: Ptr<Ptr<Node_14>>,
}
pub fn test_reference_subfields_15() {
    let index: Value<Index_16> = Rc::new(RefCell::new(Index_16 { value: 0_u32 }));
    let other: Value<Index_16> = Rc::new(RefCell::new(Index_16 { value: 77_u32 }));
    let mut a: [Slot_17; 2] = [
        Slot_17 {
            ref_: index.as_pointer(),
        },
        Slot_17 {
            ref_: other.as_pointer(),
        },
    ];
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            field_ptr!(a[({ (*index.borrow()).value }) as usize].ref_, value)
        }) {
            (__tmp_82, __tmp_83) => __tmp_83.with_mut(|__tmp_83| {
                (*__tmp_83) = (*__tmp_83).wrapping_add(__tmp_82);
                (*__tmp_83)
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
            field_ptr!(a[({ (*index.borrow()).value }) as usize].ref_, value)
        }) {
            (__tmp_84, __tmp_85) => __tmp_85.with_mut(|__tmp_85| {
                (*__tmp_85) = __tmp_84;
                (*__tmp_85)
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
pub fn test_reference_subfields_18() {
    let index: Value<Index_19> = Rc::new(RefCell::new(Index_19 { value: 0_i16 }));
    let other: Value<Index_19> = Rc::new(RefCell::new(Index_19 { value: 77_i16 }));
    let mut a: [Slot_20; 2] = [
        Slot_20 {
            ref_: index.as_pointer(),
        },
        Slot_20 {
            ref_: other.as_pointer(),
        },
    ];
    let mut result: i16 = ({
        match ({ 1 }, {
            field_ptr!(a[({ (*index.borrow()).value }) as usize].ref_, value)
        }) {
            (__tmp_86, __tmp_87) => __tmp_87.with_mut(|__tmp_87| {
                (*__tmp_87) = (((*__tmp_87) as i32) + __tmp_86) as i16;
                (*__tmp_87)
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
            field_ptr!(a[({ (*index.borrow()).value }) as usize].ref_, value)
        }) {
            (__tmp_88, __tmp_89) => __tmp_89.with_mut(|__tmp_89| {
                (*__tmp_89) = __tmp_88;
                (*__tmp_89)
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Index_16 {
    #[offset(0)]
    pub value: u32,
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Slot_17 {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<Index_16>,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(2)]
pub struct Index_19 {
    #[offset(0)]
    pub value: i16,
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Slot_20 {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<Index_19>,
}
pub fn test_captured_alias_21() {
    let x: Value<i16> = Rc::new(RefCell::new(10_i16));
    let p: Value<Ptr<i16>> = Rc::new(RefCell::new((x.as_pointer())));
    let f: Value<FnPtr<fn() -> i16>> = Rc::new(RefCell::new(lambda!(
        {
            let x: Ptr<i16> = x.as_pointer();
            let p: Ptr<Ptr<i16>> = p.as_pointer();
        },
        || -> i16 {
            return ({
                let __tmp_90 = {
                    (p.read()).write((-1_i32 as i16));
                    0.5_f64
                };
                x.write({ (((x.read()) as f64) + __tmp_90) as i16 });
                (x.read())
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
    pub static global_22: Value<i32> = Rc::new(RefCell::new(10));
);
pub fn observe_global_23(mut assigned: i32) -> i32 {
    return (assigned + global_22.with(|rc| *rc.borrow()));
}
pub fn observe_24(mut assigned: i32, mut stored: Ptr<i32>) -> i32 {
    return ({ assigned } + { (stored.read()) });
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct GlobalRecord_Inner {
    #[offset(0)]
    pub value: i32,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct GlobalRecord {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: GlobalRecord_Inner,
}
thread_local!(
    pub static global_record_25: Value<GlobalRecord> = Rc::new(RefCell::new(GlobalRecord {
        inner: GlobalRecord_Inner { value: 10 },
    }));
);
pub fn observe_record_26(mut assigned: i32) -> i32 {
    return (assigned + { global_record_25.with(|rc| *rc.borrow()).inner.value });
}
thread_local!(
    pub static targets_27: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([10, 20])));
);
thread_local!(
    pub static cursor_28: Value<Ptr<i32>> = Rc::new(RefCell::new(targets_27.with(|v| v.decay())));
);
pub fn test_borrows_29() {
    printf!(
        b"%d\n",
        ({
            observe_global_23({
                global_22.with(|rc| *rc.borrow_mut() = 99);
                global_22.with(|rc| *rc.borrow())
            })
        })
    );
    printf!(
        b"%d\n",
        ({
            observe_global_23({
                global_22.with(|rc| *rc.borrow_mut() += 5);
                global_22.with(|rc| *rc.borrow())
            })
        })
    );
    printf!(
        b"%d\n",
        ({
            observe_global_23({
                let __rhs = ({ observe_24(0, (global_22.with(|v| v.as_pointer()))) });
                global_22.with(|rc| *rc.borrow_mut() = __rhs);
                global_22.with(|rc| *rc.borrow())
            })
        })
    );
    let mut assigned: i32 = (({
        let __tmp_91 = {
            promoted_30.with(|rc| *rc.borrow_mut() = (-1_i32 as i16));
            0.5_f64
        };
        promoted_30.with(|rc| {
            *rc.borrow_mut() = { ((promoted_30.with(|rc| *rc.borrow()) as f64) + __tmp_91) as i16 }
        });
        promoted_30.with(|rc| *rc.borrow())
    }) as i32);
    printf!(
        b"%d %d\n",
        assigned,
        (promoted_30.with(|rc| *rc.borrow()) as i32)
    );
    let aliased: Value<i16> = Rc::new(RefCell::new(10_i16));
    let mut alias: Ptr<i16> = (aliased.as_pointer());
    assigned = (({
        let __tmp_92 = {
            alias.write((-1_i32 as i16));
            0.5_f64
        };
        (*aliased.borrow_mut()) = { (((*aliased.borrow()) as f64) + __tmp_92) as i16 };
        (*aliased.borrow())
    }) as i32);
    printf!(b"%d %d\n", assigned, ((*aliased.borrow()) as i32));
    let mut enabled: bool = ({
        let __tmp_93 = {
            ({ observe_24(0, (global_22.with(|v| v.as_pointer()))) });
            0.5_f64
        };
        flag_31.with(|rc| {
            *rc.borrow_mut() =
                { ((flag_31.with(|rc| *rc.borrow()) as u8 as f64) + __tmp_93) != 0.0 }
        });
        flag_31.with(|rc| *rc.borrow())
    });
    printf!(
        b"%d %d\n",
        (enabled as i32),
        (flag_31.with(|rc| *rc.borrow()) as i32)
    );
    printf!(
        b"%d\n",
        ({
            observe_record_26({
                {
                    (*global_record_25.with(Value::clone).borrow_mut())
                        .inner
                        .value = 99;
                    { global_record_25.with(|rc| *rc.borrow()).inner.value }
                }
            })
        })
    );
    let mut shifted: Ptr<i32> = ({
        let __tmp_94 = {
            cursor_28
                .with(|rc| *rc.borrow_mut() = targets_27.with(|v| v.decay()).offset((1) as isize));
            1
        };
        cursor_28.with(|rc| {
            *rc.borrow_mut() =
                { (*cursor_28.with(Value::clone).borrow()).offset(-(__tmp_94 as isize)) }
        });
        (*cursor_28.with(Value::clone).borrow()).clone()
    });
    printf!(
        b"%d %d\n",
        (({ (*cursor_28.with(Value::clone).borrow()).clone() } == {
            targets_27.with(|v| v.decay())
        }) as i32),
        (({ (shifted).clone() } == { (*cursor_28.with(Value::clone).borrow()).clone() }) as i32)
    );
    let local: Value<i32> = Rc::new(RefCell::new(10));
    printf!(
        b"%d\n",
        ({
            observe_24(
                {
                    {
                        (*local.borrow_mut()) = 99;
                        (*local.borrow())
                    }
                },
                (local.as_pointer()),
            )
        })
    );
    printf!(
        b"%d\n",
        ({
            observe_24(
                {
                    {
                        (*local.borrow_mut()) += 5;
                        (*local.borrow())
                    }
                },
                (local.as_pointer()),
            )
        })
    );
    let record: Value<Record_32> = Rc::new(RefCell::new(Record_32 { value: 10 }));
    printf!(
        b"%d\n",
        ({
            observe_24(
                {
                    {
                        (*record.borrow_mut()).value = 99;
                        { (*record.borrow()).value }
                    }
                },
                (field_ptr!(record.as_pointer(), value)),
            )
        })
    );
    printf!(
        b"%d\n",
        ({
            observe_24(
                {
                    {
                        (*record.borrow_mut()).value += 5;
                        { (*record.borrow()).value }
                    }
                },
                (field_ptr!(record.as_pointer(), value)),
            )
        })
    );
    let first: Value<Link_33> = <Value<Link_33>>::default();
    *first.borrow_mut() = Link_33 {
        next: (first.as_pointer()),
    };
    let second: Value<Link_33> = Rc::new(RefCell::new(Link_33 {
        next: (first.as_pointer()),
    }));
    let selector: Ptr<Ptr<Link_33>> = field_ptr!(first.as_pointer(), next);
    let mut selected: Ptr<Link_33> = ({
        match ({ (second.as_pointer()) }, {
            field_ptr!((selector.read()), next)
        }) {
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
    let values: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    1_usize,
                    (Rc::new(RefCell::new(10)).as_pointer()).bind_lvalue_const(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
    printf!(
        b"%d\n",
        ({
            observe_24(
                {
                    match ({ 99 }, {
                        CxxVector::element((values.as_pointer()).bind_lvalue(), 0_usize)
                    }) {
                        (__tmp_97, __tmp_98) => __tmp_98.with_mut(|__tmp_98| {
                            (*__tmp_98) = __tmp_97;
                            (*__tmp_98)
                        }),
                    }
                },
                (CxxVector::element((values.as_pointer()).bind_lvalue(), 0_usize)),
            )
        })
    );
    printf!(
        b"%d\n",
        ({
            observe_24(
                {
                    match ({ 5 }, {
                        CxxVector::element((values.as_pointer()).bind_lvalue(), 0_usize)
                    }) {
                        (__tmp_99, __tmp_100) => __tmp_100.with_mut(|__tmp_100| {
                            (*__tmp_100) = (*__tmp_100) + __tmp_99;
                            (*__tmp_100)
                        }),
                    }
                },
                (CxxVector::element((values.as_pointer()).bind_lvalue(), 0_usize)),
            )
        })
    );
}
thread_local!(
    static promoted_30: Value<i16> = Rc::new(RefCell::new(10_i16));
);
thread_local!(
    static flag_31: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Record_32 {
    #[offset(0)]
    pub value: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Link_33 {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<Link_33>,
}
thread_local!(
    pub static selected_values_34: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::new([0_u32, 20_u32, 30_u32])));
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(1)]
pub struct IndexedBinding {}
impl IndexedBinding {
    pub fn get_1_0(this: Ptr<Self>) -> Ptr<u32> {
        return selected_values_34.with(|v| v.decay()).offset(
            ({
                let __idx0 = (0) as usize;
                selected_values_34.with(|rc| rc.borrow()[__idx0])
            }),
        );
    }
}
pub fn test_binding_35() {
    let owner: Value<IndexedBinding> = Rc::new(RefCell::new(<IndexedBinding>::default()));
    let __decomp_36: Ptr<IndexedBinding> = owner.as_pointer();
    let value: Ptr<u32> = ({ IndexedBinding::get_1_0((__decomp_36).clone()) });
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            ({ IndexedBinding::get_1_0((__decomp_36).clone()) })
        }) {
            (__tmp_101, __tmp_102) => __tmp_102.with_mut(|__tmp_102| {
                (*__tmp_102) = (*__tmp_102).wrapping_add(__tmp_101);
                (*__tmp_102)
            }),
        }
    });
    printf!(
        b"binding compound %u %u\n",
        result,
        ({
            let __idx0 = (0) as usize;
            selected_values_34.with(|rc| rc.borrow()[__idx0])
        })
    );
}
thread_local!(
    pub static initializer_target_37: Value<u32> = Rc::new(RefCell::new(10_u32));
);
pub fn mutate_initializer_38() -> u32 {
    initializer_target_37.with(|rc| *rc.borrow_mut() = 20_u32);
    return 1_u32;
}
thread_local!(
    pub static initializer_result_39: Value<u32> = Rc::new(RefCell::new(
        ({
            let __tmp_103 = ({ mutate_initializer_38() });
            {
                let __rhs = {
                    initializer_target_37
                        .with(|rc| *rc.borrow())
                        .wrapping_add(__tmp_103)
                };
                initializer_target_37.with(|rc| *rc.borrow_mut() = __rhs)
            };
            initializer_target_37.with(|rc| *rc.borrow())
        }),
    ));
);
pub fn test_alias_scopes_40(parameter: i16) {
    let parameter: Value<i16> = Rc::new(RefCell::new(parameter));
    let mut p: Ptr<i16> = (parameter.as_pointer());
    let mut result: i16 = ({
        let __tmp_104 = {
            p.write((-1_i32 as i16));
            0.5_f64
        };
        (*parameter.borrow_mut()) = { (((*parameter.borrow()) as f64) + __tmp_104) as i16 };
        (*parameter.borrow())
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
        let __tmp_105 = ({ (*mutate.borrow()).call() }).clone();
        (*local.borrow_mut()) = { (((*local.borrow()) as f64) + __tmp_105) as i16 };
        (*local.borrow())
    });
    printf!(
        b"capture %d %d\n",
        (result as i32),
        ((*local.borrow()) as i32)
    );
    printf!(
        b"initializer %u %u\n",
        initializer_result_39.with(|rc| *rc.borrow()),
        initializer_target_37.with(|rc| *rc.borrow())
    );
}
pub fn test_boxed_array_41() {
    let a: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([0_u32, 20_u32, 30_u32])));
    let mut p: Ptr<u32> = a.decay();
    let i: Value<i32> = Rc::new(RefCell::new(0));
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            a.decay().offset(
                (*a.borrow())[({
                    let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    PostfixIncrement::postfix_increment(
                        Ptr::clone(&__v.as_pointer()),
                        (i.as_pointer()).bind_lvalue(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }) as usize],
            )
        }) {
            (__tmp_106, __tmp_107) => __tmp_107.with_mut(|__tmp_107| {
                (*__tmp_107) = (*__tmp_107).wrapping_add(__tmp_106);
                (*__tmp_107)
            }),
        }
    });
    printf!(
        b"boxed compound %d %d %d %d\n",
        (*i.borrow()),
        (result as i32),
        ((*a.borrow())[(0) as usize] as i32),
        ((p.read()) as i32)
    );
    (*a.borrow_mut())[(0) as usize] = 0_u32;
    (*i.borrow_mut()) = 0;
    result = ({
        match ({ 1_u32 }, {
            a.decay().offset(
                (*a.borrow())[({
                    let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    PostfixIncrement::postfix_increment(
                        Ptr::clone(&__v.as_pointer()),
                        (i.as_pointer()).bind_lvalue(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }) as usize],
            )
        }) {
            (__tmp_108, __tmp_109) => __tmp_109.with_mut(|__tmp_109| {
                (*__tmp_109) = __tmp_108;
                (*__tmp_109)
            }),
        }
    });
    printf!(
        b"boxed simple %d %d %d %d\n",
        (*i.borrow()),
        (result as i32),
        ((*a.borrow())[(0) as usize] as i32),
        ((p.read()) as i32)
    );
    result = ({
        match ({ 1_u32 }, {
            saved_42.with(|v| v.decay()).offset(
                ({
                    let __idx0 = (0) as usize;
                    saved_42.with(|rc| rc.borrow()[__idx0])
                }),
            )
        }) {
            (__tmp_110, __tmp_111) => __tmp_111.with_mut(|__tmp_111| {
                (*__tmp_111) = (*__tmp_111).wrapping_add(__tmp_110);
                (*__tmp_111)
            }),
        }
    });
    printf!(
        b"static array %d %d\n",
        (result as i32),
        (({
            let __idx0 = (0) as usize;
            saved_42.with(|rc| rc.borrow()[__idx0])
        }) as i32)
    );
}
pub fn test_boxed_array_43() {
    let a: Value<Box<[i16]>> = Rc::new(RefCell::new(Box::new([0_i16, 20_i16, 30_i16])));
    let mut p: Ptr<i16> = a.decay();
    let i: Value<i32> = Rc::new(RefCell::new(0));
    let mut result: i16 = ({
        match ({ 1 }, {
            a.decay().offset(
                (*a.borrow())[({
                    let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    PostfixIncrement::postfix_increment(
                        Ptr::clone(&__v.as_pointer()),
                        (i.as_pointer()).bind_lvalue(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }) as usize],
            )
        }) {
            (__tmp_112, __tmp_113) => __tmp_113.with_mut(|__tmp_113| {
                (*__tmp_113) = (((*__tmp_113) as i32) + __tmp_112) as i16;
                (*__tmp_113)
            }),
        }
    });
    printf!(
        b"boxed compound %d %d %d %d\n",
        (*i.borrow()),
        (result as i32),
        ((*a.borrow())[(0) as usize] as i32),
        ((p.read()) as i32)
    );
    (*a.borrow_mut())[(0) as usize] = 0_i16;
    (*i.borrow_mut()) = 0;
    result = ({
        match ({ 1_i16 }, {
            a.decay().offset(
                (*a.borrow())[({
                    let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    PostfixIncrement::postfix_increment(
                        Ptr::clone(&__v.as_pointer()),
                        (i.as_pointer()).bind_lvalue(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }) as usize],
            )
        }) {
            (__tmp_114, __tmp_115) => __tmp_115.with_mut(|__tmp_115| {
                (*__tmp_115) = __tmp_114;
                (*__tmp_115)
            }),
        }
    });
    printf!(
        b"boxed simple %d %d %d %d\n",
        (*i.borrow()),
        (result as i32),
        ((*a.borrow())[(0) as usize] as i32),
        ((p.read()) as i32)
    );
    result = ({
        match ({ 1 }, {
            saved_44.with(|v| v.decay()).offset(
                ({
                    let __idx0 = (0) as usize;
                    saved_44.with(|rc| rc.borrow()[__idx0])
                }),
            )
        }) {
            (__tmp_116, __tmp_117) => __tmp_117.with_mut(|__tmp_117| {
                (*__tmp_117) = (((*__tmp_117) as i32) + __tmp_116) as i16;
                (*__tmp_117)
            }),
        }
    });
    printf!(
        b"static array %d %d\n",
        (result as i32),
        (({
            let __idx0 = (0) as usize;
            saved_44.with(|rc| rc.borrow()[__idx0])
        }) as i32)
    );
}
thread_local!(
    static saved_42: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([0_u32, 20_u32, 30_u32])));
);
thread_local!(
    static saved_44: Value<Box<[i16]>> = Rc::new(RefCell::new(Box::new([0_i16, 20_i16, 30_i16])));
);
thread_local!(
    pub static global_array_45: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::new([0_u32, 20_u32, 30_u32])));
);
thread_local!(
    pub static global_rows_46: Value<Box<[Box<[u32]>]>> = Rc::new(RefCell::new(Box::new([
        Box::new([0_u32, 10_u32]),
        Box::new([20_u32, 30_u32]),
    ])));
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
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
    pub static global_members_47: Value<Box<[IndexedMember]>> = Rc::new(RefCell::new(Box::new([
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
pub fn test_local_members_48() {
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
    let i: Value<i32> = Rc::new(RefCell::new(0));
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            field_ptr!(
                a.decay().offset({
                    (*a.borrow())[({
                        let __v: Value<i32> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        PostfixIncrement::postfix_increment(
                            Ptr::clone(&__v.as_pointer()),
                            (i.as_pointer()).bind_lvalue(),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }) as usize]
                        .key
                }),
                value
            )
        }) {
            (__tmp_118, __tmp_119) => __tmp_119.with_mut(|__tmp_119| {
                (*__tmp_119) = (*__tmp_119).wrapping_add(__tmp_118);
                (*__tmp_119)
            }),
        }
    });
    printf!(
        b"member unsigned %d %u %u %u\n",
        (*i.borrow()),
        result,
        { (*a.borrow())[(0) as usize].value },
        { (*a.borrow())[(1) as usize].value }
    );
    (*i.borrow_mut()) = 0;
    {
        match ({ 1 }, {
            field_ptr!(
                a.decay().offset({
                    (*a.borrow())[({
                        let __v: Value<i32> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        PostfixIncrement::postfix_increment(
                            Ptr::clone(&__v.as_pointer()),
                            (i.as_pointer()).bind_lvalue(),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }) as usize]
                        .key
                }),
                promoted
            )
        }) {
            (__tmp_120, __tmp_121) => __tmp_121.with_mut(|__tmp_121| {
                (*__tmp_121) = (((*__tmp_121) as i32) + __tmp_120) as i16;
            }),
        }
    };
    printf!(
        b"member promoted %d %d %d\n",
        (*i.borrow()),
        ({ (*a.borrow())[(0) as usize].promoted } as i32),
        ({ (*a.borrow())[(1) as usize].promoted } as i32)
    );
    (*i.borrow_mut()) = 0;
    result = ({
        match ({ 99_u32 }, {
            field_ptr!(
                a.decay().offset({
                    (*a.borrow())[({
                        let __v: Value<i32> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        PostfixIncrement::postfix_increment(
                            Ptr::clone(&__v.as_pointer()),
                            (i.as_pointer()).bind_lvalue(),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }) as usize]
                        .key
                }),
                value
            )
        }) {
            (__tmp_122, __tmp_123) => __tmp_123.with_mut(|__tmp_123| {
                (*__tmp_123) = __tmp_122;
                (*__tmp_123)
            }),
        }
    });
    printf!(
        b"member simple %d %u %u %u\n",
        (*i.borrow()),
        result,
        { (*a.borrow())[(0) as usize].value },
        { (*a.borrow())[(1) as usize].value }
    );
    printf!(b"member alias %u\n", p.with(|__s| __s.value));
}
pub fn test_global_members_49() {
    let i: Value<i32> = Rc::new(RefCell::new(0));
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            field_ptr!(
                global_members_47.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = ({
                            let __v: Value<i32> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            PostfixIncrement::postfix_increment(
                                Ptr::clone(&__v.as_pointer()),
                                (i.as_pointer()).bind_lvalue(),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }) as usize;
                        global_members_47.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            )
        }) {
            (__tmp_124, __tmp_125) => __tmp_125.with_mut(|__tmp_125| {
                (*__tmp_125) = (*__tmp_125).wrapping_add(__tmp_124);
                (*__tmp_125)
            }),
        }
    });
    printf!(
        b"member unsigned %d %u %u %u\n",
        (*i.borrow()),
        result,
        {
            ({
                let __idx0 = (0) as usize;
                global_members_47.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                global_members_47.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
    (*i.borrow_mut()) = 0;
    {
        match ({ 1 }, {
            field_ptr!(
                global_members_47.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = ({
                            let __v: Value<i32> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            PostfixIncrement::postfix_increment(
                                Ptr::clone(&__v.as_pointer()),
                                (i.as_pointer()).bind_lvalue(),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }) as usize;
                        global_members_47.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                promoted
            )
        }) {
            (__tmp_126, __tmp_127) => __tmp_127.with_mut(|__tmp_127| {
                (*__tmp_127) = (((*__tmp_127) as i32) + __tmp_126) as i16;
            }),
        }
    };
    printf!(
        b"member promoted %d %d %d\n",
        (*i.borrow()),
        ({
            ({
                let __idx0 = (0) as usize;
                global_members_47.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32),
        ({
            ({
                let __idx0 = (1) as usize;
                global_members_47.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32)
    );
    (*i.borrow_mut()) = 0;
    result = ({
        match ({ 99_u32 }, {
            field_ptr!(
                global_members_47.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = ({
                            let __v: Value<i32> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            PostfixIncrement::postfix_increment(
                                Ptr::clone(&__v.as_pointer()),
                                (i.as_pointer()).bind_lvalue(),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }) as usize;
                        global_members_47.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            )
        }) {
            (__tmp_128, __tmp_129) => __tmp_129.with_mut(|__tmp_129| {
                (*__tmp_129) = __tmp_128;
                (*__tmp_129)
            }),
        }
    });
    printf!(
        b"member simple %d %u %u %u\n",
        (*i.borrow()),
        result,
        {
            ({
                let __idx0 = (0) as usize;
                global_members_47.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                global_members_47.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
}
pub fn test_static_members_50() {
    let i: Value<i32> = Rc::new(RefCell::new(0));
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            field_ptr!(
                a_51.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = ({
                            let __v: Value<i32> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            PostfixIncrement::postfix_increment(
                                Ptr::clone(&__v.as_pointer()),
                                (i.as_pointer()).bind_lvalue(),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }) as usize;
                        a_51.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            )
        }) {
            (__tmp_130, __tmp_131) => __tmp_131.with_mut(|__tmp_131| {
                (*__tmp_131) = (*__tmp_131).wrapping_add(__tmp_130);
                (*__tmp_131)
            }),
        }
    });
    printf!(
        b"member unsigned %d %u %u %u\n",
        (*i.borrow()),
        result,
        {
            ({
                let __idx0 = (0) as usize;
                a_51.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                a_51.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
    (*i.borrow_mut()) = 0;
    {
        match ({ 1 }, {
            field_ptr!(
                a_51.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = ({
                            let __v: Value<i32> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            PostfixIncrement::postfix_increment(
                                Ptr::clone(&__v.as_pointer()),
                                (i.as_pointer()).bind_lvalue(),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }) as usize;
                        a_51.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                promoted
            )
        }) {
            (__tmp_132, __tmp_133) => __tmp_133.with_mut(|__tmp_133| {
                (*__tmp_133) = (((*__tmp_133) as i32) + __tmp_132) as i16;
            }),
        }
    };
    printf!(
        b"member promoted %d %d %d\n",
        (*i.borrow()),
        ({
            ({
                let __idx0 = (0) as usize;
                a_51.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32),
        ({
            ({
                let __idx0 = (1) as usize;
                a_51.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32)
    );
    (*i.borrow_mut()) = 0;
    result = ({
        match ({ 99_u32 }, {
            field_ptr!(
                a_51.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = ({
                            let __v: Value<i32> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            PostfixIncrement::postfix_increment(
                                Ptr::clone(&__v.as_pointer()),
                                (i.as_pointer()).bind_lvalue(),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }) as usize;
                        a_51.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            )
        }) {
            (__tmp_134, __tmp_135) => __tmp_135.with_mut(|__tmp_135| {
                (*__tmp_135) = __tmp_134;
                (*__tmp_135)
            }),
        }
    });
    printf!(
        b"member simple %d %u %u %u\n",
        (*i.borrow()),
        result,
        {
            ({
                let __idx0 = (0) as usize;
                a_51.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                a_51.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
}
thread_local!(
    static a_51: Value<Box<[IndexedMember]>> = Rc::new(RefCell::new(Box::new([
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
    pub static scoped_values_52: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::new([10_u32, 20_u32])));
);
thread_local!(
    pub static scoped_pointers_53: Value<Box<[Ptr<u32>]>> = Rc::new(RefCell::new(Box::new([
        scoped_values_52.with(|v| v.decay()),
    ])));
);
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct PointerSelector {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<u32>,
}
thread_local!(
    pub static scoped_record_54: Value<PointerSelector> = Rc::new(RefCell::new(PointerSelector {
        ptr: scoped_values_52.with(|v| v.decay()),
    }));
);
pub fn test_scoped_pointer_selectors_55() {
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut a: u32 = ({
        elem!(
            ({
                let __idx0 = (i) as usize;
                scoped_pointers_53.with(|rc| rc.borrow()[__idx0].clone())
            }),
            j
        )
        .write(3_u32);
        (elem!(
            ({
                let __idx0 = (i) as usize;
                scoped_pointers_53.with(|rc| rc.borrow()[__idx0].clone())
            }),
            j
        )
        .read())
    });
    let mut b: u32 = ({
        elem!(
            ({
                let __idx0 = (i) as usize;
                saved_56.with(|rc| rc.borrow()[__idx0].clone())
            }),
            j
        )
        .write(4_u32);
        (elem!(
            ({
                let __idx0 = (i) as usize;
                saved_56.with(|rc| rc.borrow()[__idx0].clone())
            }),
            j
        )
        .read())
    });
    let mut c: u32 = ({
        elem!(
            { (*scoped_record_54.with(Value::clone).borrow()).ptr.clone() },
            j
        )
        .write(5_u32);
        (elem!(
            { (*scoped_record_54.with(Value::clone).borrow()).ptr.clone() },
            j
        )
        .read())
    });
    let mut d: u32 = ({
        elem!(
            { (*saved_record_57.with(Value::clone).borrow()).ptr.clone() },
            j
        )
        .write(6_u32);
        (elem!(
            { (*saved_record_57.with(Value::clone).borrow()).ptr.clone() },
            j
        )
        .read())
    });
    printf!(
        b"scoped pointers %u %u %u %u %u\n",
        a,
        b,
        c,
        d,
        ({
            let __idx0 = (j) as usize;
            scoped_values_52.with(|rc| rc.borrow()[__idx0])
        })
    );
}
thread_local!(
    static saved_56: Value<Box<[Ptr<u32>]>> = Rc::new(RefCell::new(Box::new([
        scoped_values_52.with(|v| v.decay())
    ])));
);
thread_local!(
    static saved_record_57: Value<PointerSelector> = Rc::new(RefCell::new(PointerSelector {
        ptr: scoped_values_52.with(|v| v.decay()),
    }));
);
pub fn test_stable_containers_58() {
    let k: Value<i32> = Rc::new(RefCell::new(1));
    let mut key: u8 = 3_u8;
    let buf: Value<CxxVector<u8>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<u8, CxxStdAllocator<u8>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    2_usize,
                    (Rc::new(RefCell::new(10_u8)).as_pointer()).bind_lvalue_const(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
    {
        match ({ (key as i32) }, {
            CxxVector::element(
                (buf.as_pointer()).bind_lvalue(),
                ({ ((*k.borrow()) as usize) }),
            )
        }) {
            (__tmp_136, __tmp_137) => __tmp_137.with_mut(|__tmp_137| {
                (*__tmp_137) = (((*__tmp_137) as i32) ^ __tmp_136) as u8;
            }),
        }
    };
    let a: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[u32]>::from([10_u32, 20_u32])));
    (*a.borrow_mut())[((*k.borrow()) as usize)] =
        { ({ (*a.borrow())[((*k.borrow()) as usize)] }).wrapping_add((1_u32 as u32)) };
    let mut s: Vec<i8> = {
        let mut __bytes = Ptr::<i8>::from_string_literal(b"ab").to_c_bytes();
        __bytes.push(0);
        __bytes
    };
    s[((*k.borrow()) as usize)] = { ((s[((*k.borrow()) as usize)] as i32) + 1) as i8 };
    let owner: Value<Counts_59> = Rc::new(RefCell::new(Counts_59 {
        counts: {
            object!(__v, CxxVector::<u32, CxxStdAllocator<u32>>, |__this| {
                Constructor::constructor(
                    __this,
                    (
                        (Rc::new(RefCell::new(CxxInitializerList::new([10_u32, 20_u32])))
                            .as_pointer())
                        .bind_parameter_object(),
                    ),
                )
            });
            move_constructed(&__v.as_pointer())
        },
    }));
    {
        match ({ 1_u32 }, {
            CxxVector::element(
                (field_ptr!(owner.as_pointer(), counts)).bind_lvalue(),
                ({ ((*k.borrow()) as usize) }),
            )
        }) {
            (__tmp_138, __tmp_139) => __tmp_139.with_mut(|__tmp_139| {
                (*__tmp_139) = (*__tmp_139).wrapping_add(__tmp_138);
            }),
        }
    };
    let v: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    2_usize,
                    (Rc::new(RefCell::new(10)).as_pointer()).bind_lvalue_const(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
    let vector_values: Value<CxxVector<u32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<u32, CxxStdAllocator<u32>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    2_usize,
                    (Rc::new(RefCell::new(10_u32)).as_pointer()).bind_lvalue_const(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
    let vr: Ptr<CxxVector<u32>> = vector_values.as_pointer();
    {
        match ({ 1_u32 }, {
            CxxVector::element(((vr).clone()).bind_lvalue(), ({ ((*k.borrow()) as usize) }))
        }) {
            (__tmp_140, __tmp_141) => __tmp_141.with_mut(|__tmp_141| {
                (*__tmp_141) = (*__tmp_141).wrapping_add(__tmp_140);
            }),
        }
    };
    let ps: Value<CxxVector<Pair_60>> = Rc::new(RefCell::new({
        object!(
            __v,
            CxxVector::<Pair_60, CxxStdAllocator<Pair_60>>,
            |__this| Constructor::constructor(
                __this,
                (
                    2_usize,
                    (Rc::new(RefCell::new(Pair_60 { u: 10_u32, f: 20 })).as_pointer())
                        .bind_lvalue_const()
                )
            )
        );
        move_constructed(&__v.as_pointer())
    }));
    {
        match ({ 1_u32 }, {
            field_ptr!(
                CxxVector::element(
                    (ps.as_pointer()).bind_lvalue(),
                    ({ ((*k.borrow()) as usize) })
                ),
                u
            )
        }) {
            (__tmp_142, __tmp_143) => __tmp_143.with_mut(|__tmp_143| {
                (*__tmp_143) = (*__tmp_143).wrapping_add(__tmp_142);
            }),
        }
    };
    let mut compound: i32 = ({
        match ({ 1 }, {
            CxxVector::element(
                (v.as_pointer()).bind_lvalue(),
                ({ ((*k.borrow()) as usize) }),
            )
        }) {
            (__tmp_144, __tmp_145) => __tmp_145.with_mut(|__tmp_145| {
                (*__tmp_145) = (*__tmp_145) + __tmp_144;
                (*__tmp_145)
            }),
        }
    });
    let mut simple: i32 = ({
        match ({ 2 }, {
            CxxVector::element(
                (v.as_pointer()).bind_lvalue(),
                ({ ((*k.borrow()) as usize) }),
            )
        }) {
            (__tmp_146, __tmp_147) => __tmp_147.with_mut(|__tmp_147| {
                (*__tmp_147) = __tmp_146;
                (*__tmp_147)
            }),
        }
    });
    let mut member: i32 = ({
        match ({ 4 }, {
            field_ptr!(
                CxxVector::element(
                    (ps.as_pointer()).bind_lvalue(),
                    ({ ((*k.borrow()) as usize) })
                ),
                f
            )
        }) {
            (__tmp_148, __tmp_149) => __tmp_149.with_mut(|__tmp_149| {
                (*__tmp_149) = __tmp_148;
                (*__tmp_149)
            }),
        }
    });
    let g: Value<CxxVector<CxxVector<i32>>> = Rc::new(RefCell::new({
        object!(
            __v,
            CxxVector::<CxxVector<i32>, CxxStdAllocator<CxxVector<i32>>>,
            |__this| Constructor::constructor(
                __this,
                (
                    2_usize,
                    (Rc::new(RefCell::new({
                        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
                            Constructor::constructor(
                                __this,
                                (
                                    2_usize,
                                    (Rc::new(RefCell::new(10)).as_pointer()).bind_lvalue_const(),
                                ),
                            )
                        });
                        move_constructed(&__v.as_pointer())
                    }))
                    .as_pointer())
                    .bind_lvalue_const()
                )
            )
        );
        move_constructed(&__v.as_pointer())
    }));
    let mut nested: i32 = ({
        match ({ 5 }, {
            CxxVector::element(
                (CxxVector::element(
                    (g.as_pointer()).bind_lvalue(),
                    ({ ((*k.borrow()) as usize) }),
                ))
                .bind_lvalue(),
                ({ ((*k.borrow()) as usize) }),
            )
        }) {
            (__tmp_150, __tmp_151) => __tmp_151.with_mut(|__tmp_151| {
                (*__tmp_151) = __tmp_150;
                (*__tmp_151)
            }),
        }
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
        ((CxxVector::element(
            (buf.as_pointer()).bind_lvalue(),
            ({ ((*k.borrow()) as usize) })
        )
        .read()) as u32),
        { (*a.borrow())[((*k.borrow()) as usize)] },
        (s[((*k.borrow()) as usize)] as i32),
        (CxxVector::element(
            (field_ptr!(owner.as_pointer(), counts)).bind_lvalue(),
            ({ ((*k.borrow()) as usize) })
        )
        .read()),
        (CxxVector::element(((vr).clone()).bind_lvalue(), ({ ((*k.borrow()) as usize) })).read()),
        CxxVector::element(
            (ps.as_pointer()).bind_lvalue(),
            ({ ((*k.borrow()) as usize) })
        )
        .with(|__s| __s.u),
        compound,
        simple,
        member,
        nested,
        indirect
    );
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind_lvalue(),
    )));
    let mut iterator_value: u32 = (({
        match ({ 1_u32 }, {
            Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
        }) {
            (__tmp_152, __tmp_153) => __tmp_153.with_mut(|__tmp_153| {
                (*__tmp_153) = (((*__tmp_153) as u32).wrapping_add(__tmp_152)) as i32;
                (*__tmp_153)
            }),
        }
    }) as u32);
    let m: Value<Map<i32, (Value<i32>, Value<u32>)>> = Rc::new(RefCell::new(Map::new()));
    ({ (*m.borrow_mut()).subscript(k.as_pointer(), || 0_u32) }).write(10_u32);
    let mut mapped_value: u32 = ({
        match ({ 1_u32 }, {
            ({ (*m.borrow_mut()).subscript(k.as_pointer(), || 0_u32) })
        }) {
            (__tmp_154, __tmp_155) => __tmp_155.with_mut(|__tmp_155| {
                (*__tmp_155) = (*__tmp_155).wrapping_add(__tmp_154);
                (*__tmp_155)
            }),
        }
    });
    printf!(b"nonflat values %u %u\n", iterator_value, mapped_value);
}
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct Counts_59 {
    #[offset(0)]
    #[byte_size(24)]
    pub counts: CxxVector<u32>,
}
impl Counts_59 {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, counts).write({
            object!(__v, CxxVector::<u32, CxxStdAllocator<u32>>);
            move_constructed(&__v.as_pointer())
        });
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Pair_60 {
    #[offset(0)]
    pub u: u32,
    #[offset(4)]
    pub f: i32,
}
pub fn test_library_call_61() {
    let n: Value<i32> = Rc::new(RefCell::new(0));
    let mut p: Ptr<i32> = (n.as_pointer());
    (*n.borrow_mut()) = ((({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"library call").to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
            true => 0,
            false => -1,
        }
    } >= 0) as i32)
        + 1);
    printf!(b"library call %d\n", (p.read()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_stable_containers_58() });
    ({ test_scoped_pointer_selectors_55() });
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
    let mut selector: Index_62 = Index_62 { value: 1 };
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
    value = ({
        match ({ 1 }, { a.decay().offset((alias.read())) }) {
            (__tmp_156, __tmp_157) => __tmp_157.with_mut(|__tmp_157| {
                (*__tmp_157) = __tmp_156;
                (*__tmp_157)
            }),
        }
    });
    printf!(
        b"aliased index %d %d %d\n",
        value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    let mut pointer: Ptr<i32> = a.decay();
    let reference: Ptr<i32> = a.decay();
    value = ({
        elem!(pointer, index).write(66);
        (elem!(pointer, index).read())
    });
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
    value = ({
        elem!(pointer, selector.value).write(55);
        (elem!(pointer, selector.value).read())
    });
    reference_value = ({
        elem!(reference, indices[(0) as usize]).write(44);
        (elem!(reference, indices[(0) as usize]).read())
    });
    deref_value = ({
        (pointer.offset((selector.value) as isize)).write(33);
        ((pointer.offset((selector.value) as isize)).read())
    });
    printf!(
        b"aggregate selectors %d %d %d %d\n",
        value,
        reference_value,
        deref_value,
        (*a.borrow())[(1) as usize]
    );
    let mut owner: Owner_63 = Owner_63 {
        values: Box::new([0, 20]),
        index: 0,
    };
    value = ({
        match (
            { 1 },
            &mut (owner.values[(owner.values[(0) as usize]) as usize]),
        ) {
            (__tmp_158, __tmp_159) => {
                (*__tmp_159) = __tmp_158;
                (*__tmp_159)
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
    let alias_selector: Value<Index_62> = Rc::new(RefCell::new(Index_62 { value: 0 }));
    let mut member_alias: Ptr<i32> = (field_ptr!(alias_selector.as_pointer(), value));
    value = ({
        match ({ 1 }, {
            member_alias.offset(({ (*alias_selector.borrow()).value }) as isize)
        }) {
            (__tmp_160, __tmp_161) => __tmp_161.with_mut(|__tmp_161| {
                (*__tmp_161) = __tmp_160;
                (*__tmp_161)
            }),
        }
    });
    printf!(b"member alias %d %d\n", value, {
        (*alias_selector.borrow()).value
    });
    let self_index: Value<i32> = Rc::new(RefCell::new(0));
    let mut self_: Ptr<i32> = (self_index.as_pointer());
    value = ({
        match ({ 1 }, { self_.offset((*self_index.borrow()) as isize) }) {
            (__tmp_162, __tmp_163) => __tmp_163.with_mut(|__tmp_163| {
                (*__tmp_163) = __tmp_162;
                (*__tmp_163)
            }),
        }
    });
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
                    (captured_pointer.read()).offset((captured_index.read()) as isize)
                }) {
                    (__tmp_164, __tmp_165) => __tmp_165.with_mut(|__tmp_165| {
                        (*__tmp_165) = __tmp_164;
                        (*__tmp_165)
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
    ({ test_local_members_48() });
    ({ test_global_members_49() });
    ({ test_static_members_50() });
    ({ test_reference_members_5() });
    ({ test_reference_members_7() });
    ({ test_reference_members_9() });
    ({ test_pointer_elements_11() });
    ({ test_reference_pointer_13() });
    ({ test_reference_subfields_15() });
    ({ test_reference_subfields_18() });
    ({ test_captured_alias_21() });
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_comma_3() });
    ({ test_comma_4() });
    let values: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([10_u32, 20_u32])));
    let ref_: Ptr<u32> = values.decay();
    let i: Value<i32> = Rc::new(RefCell::new(0));
    let mut result: u32 = ({
        match ({ 5_u32 }, {
            {
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                (ref_).clone()
            }
            .offset((0) as isize)
        }) {
            (__tmp_166, __tmp_167) => __tmp_167.with_mut(|__tmp_167| {
                (*__tmp_167) = (*__tmp_167).wrapping_add(__tmp_166);
                (*__tmp_167)
            }),
        }
    });
    printf!(
        b"array reference %d %u %u\n",
        (*i.borrow()),
        result,
        (*values.borrow())[(0) as usize]
    );
    ({ test_borrows_29() });
    ({ test_binding_35() });
    ({ test_library_call_61() });
    ({ test_alias_scopes_40(10_i16) });
    ({ test_boxed_array_41() });
    ({ test_boxed_array_43() });
    let mut global_result: u32 = ({
        match ({ 1_u32 }, {
            global_array_45.with(|v| v.decay()).offset(
                ({
                    let __idx0 = (0) as usize;
                    global_array_45.with(|rc| rc.borrow()[__idx0])
                }),
            )
        }) {
            (__tmp_168, __tmp_169) => __tmp_169.with_mut(|__tmp_169| {
                (*__tmp_169) = (*__tmp_169).wrapping_add(__tmp_168);
                (*__tmp_169)
            }),
        }
    });
    printf!(
        b"global array %u %u\n",
        global_result,
        ({
            let __idx0 = (0) as usize;
            global_array_45.with(|rc| rc.borrow()[__idx0])
        })
    );
    (*i.borrow_mut()) = 0;
    result = ({
        match ({ 1_u32 }, {
            global_rows_46
                .with(|v| v.decay())
                .offset(
                    ({
                        let __idx0 = ({
                            let __v: Value<i32> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            PostfixIncrement::postfix_increment(
                                Ptr::clone(&__v.as_pointer()),
                                (i.as_pointer()).bind_lvalue(),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }) as usize;
                        let __idx1 = (0) as usize;
                        global_rows_46.with(|rc| rc.borrow()[__idx0][__idx1])
                    }),
                )
                .decay()
                .offset(0)
        }) {
            (__tmp_170, __tmp_171) => __tmp_171.with_mut(|__tmp_171| {
                (*__tmp_171) = (*__tmp_171).wrapping_add(__tmp_170);
                (*__tmp_171)
            }),
        }
    });
    printf!(
        b"nested array %d %u %u %u\n",
        (*i.borrow()),
        result,
        ({
            let __idx0 = (0) as usize;
            let __idx1 = (0) as usize;
            global_rows_46.with(|rc| rc.borrow()[__idx0][__idx1])
        }),
        ({
            let __idx0 = (1) as usize;
            let __idx1 = (0) as usize;
            global_rows_46.with(|rc| rc.borrow()[__idx0][__idx1])
        })
    );
    return 0;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Index_62 {
    #[offset(0)]
    pub value: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(12)]
pub struct Owner_63 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub values: Box<[i32]>,
    #[offset(8)]
    pub index: i32,
}
pub fn __cpp2rust_init_globals() {
    let _ = global_22.with(|_| ());
    let _ = global_record_25.with(|_| ());
    let _ = targets_27.with(|_| ());
    let _ = cursor_28.with(|_| ());
    let _ = selected_values_34.with(|_| ());
    let _ = initializer_target_37.with(|_| ());
    let _ = initializer_result_39.with(|_| ());
    let _ = global_array_45.with(|_| ());
    let _ = global_rows_46.with(|_| ());
    let _ = global_members_47.with(|_| ());
    let _ = scoped_values_52.with(|_| ());
    let _ = scoped_pointers_53.with(|_| ());
    let _ = scoped_record_54.with(|_| ());
}
