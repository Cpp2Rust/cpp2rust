// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> u8 {
    Default::default()
}

fn t2() -> usize {
    0_usize
}

fn t3() -> isize {
    0_isize
}

fn t4() -> isize {
    0_isize
}

fn t5() -> usize {
    0_usize
}

fn t6() -> isize {
    0_isize
}

fn t9() -> usize {
    0_usize
}

fn f1<T1>(a0: u8, a1: T1) -> u8
where
    u32: ::std::ops::Shl<T1, Output = u32>,
{
    ((a0 as u32) << a1) as u8
}

fn f2<T1>(a0: u8, a1: T1) -> u8
where
    u32: ::std::ops::Shr<T1, Output = u32>,
{
    ((a0 as u32) >> a1) as u8
}

unsafe fn f3<T1>(a0: *mut u8, a1: T1) -> LvalueRef<u8>
where
    u32: ::std::ops::Shl<T1, Output = u32>,
{
    *a0 = ((*a0 as u32) << a1) as u8;
    ReferenceBinding::bind_lvalue(a0)
}

unsafe fn f4<T1>(a0: *mut u8, a1: T1) -> LvalueRef<u8>
where
    u32: ::std::ops::Shr<T1, Output = u32>,
{
    *a0 = ((*a0 as u32) >> a1) as u8;
    ReferenceBinding::bind_lvalue(a0)
}
