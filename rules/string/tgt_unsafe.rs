// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> Vec<libc::c_char> {
    vec![0]
}

fn t4() -> Vec<libc::c_char> {
    vec![0]
}

fn t5() -> *mut libc::c_char {
    ::std::ptr::null_mut()
}

fn t6() -> *const libc::c_char {
    ::std::ptr::null()
}

fn t3() -> usize {
    0_usize
}

fn t7() -> libc::c_char {
    0 as libc::c_char
}

unsafe fn f1(a0: *const Vec<libc::c_char>, a1: usize, a2: usize) -> Vec<libc::c_char> {
    let __range = a1..::std::cmp::min(a1 + a2, (*a0).len() - 1);
    let mut __tmp1 = (&*a0)[__range].to_vec();
    __tmp1.push(0);
    __tmp1
}
fn f2(a0: Vec<libc::c_char>) -> usize {
    (a0.len() - 1)
}
unsafe fn f3(a0: Vec<libc::c_char>, a1: *const libc::c_char) -> Vec<libc::c_char> {
    let mut __tmp2 = a0;
    __tmp2.pop();
    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
        a1,
        (0..).position(|i| *a1.add(i) == 0).unwrap(),
    ));
    __tmp2.push(0);
    __tmp2
}
unsafe fn f4(
    a0: &mut Vec<libc::c_char>,
    a1: *mut libc::c_char,
    a2: usize,
) -> LvalueRef<Vec<libc::c_char>> {
    a0.splice(a0.len().saturating_sub(1)..a0.len(), {
        let mut v = ::std::slice::from_raw_parts(a1, a2).to_vec();
        v.push(0);
        v
    });
    (&raw mut *a0).bind_lvalue()
}
fn f5(a0: Vec<libc::c_char>) -> *const libc::c_char {
    a0.as_ptr()
}
fn f6(a0: &mut Vec<libc::c_char>) -> *const libc::c_char {
    a0.as_mut_ptr()
}
unsafe fn f7(a0: *const libc::c_char, a1: usize) -> Vec<libc::c_char> {
    std::slice::from_raw_parts(a0, a1)
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect()
}
// TODO: this does not care for a1
use std::io::Read;

unsafe fn f8(a0: *mut std::fs::File, a1: *mut std::fs::File) -> Vec<libc::c_char> {
    let mut __bytes: Vec<u8> = Vec::new();
    (&*a0)
        .read_to_end(&mut __bytes)
        .expect("couldn't read the file");
    let mut __buf: Vec<libc::c_char> = __bytes.iter().map(|&b| b as libc::c_char).collect();
    __buf.push(0);
    __buf
}

fn f9(a0: usize, a1: libc::c_char) -> Vec<libc::c_char> {
    vec![a1; (a0) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect()
}
unsafe fn f10(a0: *const libc::c_char) -> Vec<libc::c_char> {
    std::slice::from_raw_parts(a0, (0..).take_while(|&i| *a0.add(i) != 0).count() + 1).to_vec()
}
fn f11(a0: Vec<libc::c_char>) -> *const libc::c_char {
    a0.as_ptr()
}
fn f12(a0: &mut Vec<libc::c_char>) -> RandomAccessIterator<libc::c_char> {
    RandomAccessIterator::Vec(a0.as_mut_ptr())
}
fn f13(a0: &mut Vec<libc::c_char>, a1: usize) {
    a0.pop();
    a0.resize((a1) as usize, 0);
    a0.push(0)
}
unsafe fn f14(
    a0: &mut Vec<libc::c_char>,
    a1: usize,
    a2: usize,
    a3: *const libc::c_char,
    a4: usize,
) -> LvalueRef<Vec<libc::c_char>> {
    a0.splice(a1..a1 + a2, ::std::slice::from_raw_parts(a3, a4).to_vec());
    (&raw mut *a0).bind_lvalue()
}
unsafe fn f15(a0: &mut Vec<libc::c_char>) -> RandomAccessIterator<libc::c_char> {
    RandomAccessIterator::Vec(a0.as_mut_ptr().add(a0.len() - 1))
}
unsafe fn f16(a0: Vec<libc::c_char>, a1: *const libc::c_char) -> usize {
    match a0.iter().rposition(|&c| {
        ::std::ffi::CStr::from_ptr(a1)
            .to_bytes()
            .contains(&(c as u8))
    }) {
        Some(idx) => idx,
        None => usize::MAX,
    }
}
unsafe fn f17(a0: Vec<libc::c_char>, a1: *const libc::c_char) -> Vec<libc::c_char> {
    let mut __tmp2 = a0;
    __tmp2.pop();
    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
        a1,
        (0..).position(|i| *a1.add(i) == 0).unwrap(),
    ));
    __tmp2.push(0);
    __tmp2
}
unsafe fn f18(a0: Vec<libc::c_char>, a1: *const libc::c_char) -> bool {
    a0 == {
        std::slice::from_raw_parts(a1, (0..).take_while(|&i| *a1.add(i) != 0).count() + 1).to_vec()
    }
}
fn f19(a0: Vec<libc::c_char>) -> usize {
    (a0.len() - 1)
}
fn f21(a0: &mut Vec<libc::c_char>, a1: usize, a2: libc::c_char) -> LvalueRef<Vec<libc::c_char>> {
    a0.splice(
        a0.len() - 1..a0.len() - 1,
        ::std::vec::from_elem(a2, a1 as usize),
    );
    (&raw mut *a0).bind_lvalue()
}

fn f22(a0: Vec<libc::c_char>) -> bool {
    a0.len() <= 1
}

fn f23() -> Vec<libc::c_char> {
    vec![0]
}

fn f24(a0: &mut Vec<libc::c_char>) {
    a0.clear();
    a0.push(0)
}

fn f41(a0: &mut Vec<libc::c_char>, a1: libc::c_char) {
    a0.pop();
    a0.push(a1);
    a0.push(0)
}

fn f25(a0: &mut Vec<libc::c_char>) {
    a0.shrink_to_fit()
}

fn f26(a0: &mut Vec<libc::c_char>, a1: usize) -> LvalueRef<libc::c_char> {
    if a1 >= a0.len() - 1 {
        panic!("out of bounds access")
    }
    (&mut a0[a1]).bind_lvalue()
}

fn f27(a0: Vec<libc::c_char>) -> Vec<libc::c_char> {
    a0.clone()
}

fn f28(a0: &mut Vec<libc::c_char>) -> Vec<libc::c_char> {
    std::mem::replace(&mut *a0, vec![0])
}

fn f29(a0: &mut Vec<libc::c_char>, a1: Vec<libc::c_char>) -> LvalueRef<Vec<libc::c_char>> {
    *a0 = a1;
    (&raw mut *a0).bind_lvalue()
}

unsafe fn f30(
    a0: &mut Vec<libc::c_char>,
    a1: &mut Vec<libc::c_char>,
) -> LvalueRef<Vec<libc::c_char>> {
    *a0 = move_constructed(&mut *a1);
    (&raw mut *a0).bind_lvalue()
}

unsafe fn f31(a0: Vec<libc::c_char>, a1: *const libc::c_char) -> bool {
    a0 != {
        std::slice::from_raw_parts(a1, (0..).take_while(|&i| *a1.add(i) != 0).count() + 1).to_vec()
    }
}

unsafe fn f32(a0: Vec<libc::c_char>, a1: *const libc::c_char, a2: usize) -> usize {
    let __hay = &a0[..a0.len() - 1];
    let __needle = ::std::slice::from_raw_parts(a1, libc::strlen(a1));
    (a2..=__hay.len().saturating_sub(__needle.len()))
        .find(|&__i| __hay[__i..].starts_with(__needle))
        .unwrap_or(usize::MAX)
}

// The digits, and the terminator.
fn f33(a0: i32) -> Vec<libc::c_char> {
    a0.format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f34(a0: i64) -> Vec<libc::c_char> {
    a0.format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f35(a0: i64) -> Vec<libc::c_char> {
    a0.format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f36(a0: u32) -> Vec<libc::c_char> {
    a0.format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f37(a0: u64) -> Vec<libc::c_char> {
    a0.format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f38(a0: u64) -> Vec<libc::c_char> {
    a0.format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

// As sprintf's %f.
fn f39(a0: f32) -> Vec<libc::c_char> {
    libcc2rs::format_c(b"%f", &[VaArg::Double(a0 as f64)])
        .into_iter()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f40(a0: f64) -> Vec<libc::c_char> {
    libcc2rs::format_c(b"%f", &[VaArg::Double(a0 as f64)])
        .into_iter()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>()
}
