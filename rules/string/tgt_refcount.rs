// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t1() -> Vec<i8> {
    vec![0]
}

fn t4() -> Vec<i8> {
    vec![0]
}

fn t5() -> Ptr<i8> {
    Ptr::null()
}

fn t6() -> Ptr<i8> {
    Ptr::null()
}

fn t7() -> i8 {
    0_i8
}

fn f1(a0: Ptr<Vec<i8>>, a1: usize, a2: usize) -> Vec<i8> {
    a0.with(|__s: &Vec<i8>| {
        let mut __tmp1 = __s[a1..::std::cmp::min(a1 + a2, __s.len().saturating_sub(1))].to_vec();
        __tmp1.push(0);
        __tmp1
    })
}

fn f3(a0: Vec<i8>, a1: Ptr<i8>) -> Vec<i8> {
    let mut r = a0;
    r.pop();
    a1.with_c_str(|__s| r.extend_from_slice(__s));
    r.push(0);
    r
}

fn f4(a0: Ptr<Vec<i8>>, a1: Ptr<i8>, a2: usize) -> LvalueRef<Vec<i8>> {
    let __bytes = a1.with_slice(a2, |__s| __s.to_vec());
    a0.with_mut(|__v| {
        __v.pop();
        __v.extend_from_slice(&__bytes);
        __v.push(0);
    });
    a0.bind_lvalue()
}

fn f5(a0: Ptr<i8>) -> Ptr<i8> {
    a0
}

fn f6(a0: Ptr<i8>) -> Ptr<i8> {
    a0
}

fn f7(a0: Ptr<i8>, a1: usize) -> Vec<i8> {
    let mut __v = Vec::with_capacity(a1 + 1);
    a0.with_slice(a1, |__s| __v.extend_from_slice(__s));
    __v.push(0);
    __v
}

fn f10(a0: Ptr<i8>) -> Vec<i8> {
    let mut __bytes = a0.to_c_bytes();
    __bytes.push(0);
    __bytes
}

fn f11(a0: Ptr<i8>) -> Ptr<i8> {
    a0
}

fn f12(a0: Ptr<i8>) -> RandomAccessIterator<i8> {
    RandomAccessIterator::Vec(a0)
}

fn f14(a0: Ptr<Vec<i8>>, a1: usize, a2: usize, a3: Ptr<i8>, a4: usize) -> LvalueRef<Vec<i8>> {
    let __start: usize = a1;
    let __count: usize = a2;
    let __bytes = a3.with_slice(a4, |__s| __s.to_vec());
    a0.with_mut(|__v| {
        let __end = std::cmp::min(__start + __count, __v.len().saturating_sub(1));
        __v.splice(__start..__end, __bytes);
    });
    a0.bind_lvalue()
}

fn f15(a0: Ptr<i8>) -> RandomAccessIterator<i8> {
    RandomAccessIterator::Vec(a0.to_last())
}

fn f16(a0: Vec<i8>, a1: Ptr<i8>) -> usize {
    a1.with_c_str(|__lookup| {
        a0.iter()
            .take(a0.len().saturating_sub(1))
            .rposition(|&x| __lookup.contains(&x))
            .unwrap_or(usize::MAX)
    })
}

// TODO: This should modify a0 in place
fn f17(a0: Vec<i8>, a1: Ptr<i8>) -> Vec<i8> {
    let mut __tmp2 = a0;
    __tmp2.pop();
    a1.with_c_str(|__s| __tmp2.extend_from_slice(__s));
    __tmp2.push(0);
    __tmp2
}

fn f18(a0: Vec<i8>, a1: Ptr<i8>) -> bool {
    a1.with_c_str(|__s| a0[..a0.len().saturating_sub(1)] == *__s)
}

fn f21(a0: Ptr<Vec<i8>>, a1: usize, a2: i8) -> LvalueRef<Vec<i8>> {
    let __count: usize = a1;
    let __c: i8 = a2;
    a0.with_mut(|__v| {
        __v.pop();
        __v.resize(__v.len() + __count, __c);
        __v.push(0);
    });
    a0.bind_lvalue()
}

fn f26(a0: Ptr<Vec<i8>>, a1: usize) -> LvalueRef<i8> {
    let __n: usize = a1;
    if __n >= a0.with(|__v| __v.len()) - 1 {
        panic!("out of bounds access")
    }
    a0.decay().offset(__n).bind_lvalue()
}

fn f2(a0: Vec<i8>) -> usize {
    (a0.len() - 1)
}

fn f8(a0: Ptr<std::fs::File>, a1: Ptr<std::fs::File>) -> Vec<i8> {
    use std::io::Read;
    let mut __bytes: Vec<u8> = Vec::new();
    a0.with(|__f| {
        let mut __f: &std::fs::File = __f;
        __f.read_to_end(&mut __bytes)
    })
    .expect("couldn't read the file");
    __bytes.push(0);
    CChar::from_byte_vec(__bytes)
}

fn f9(a0: usize, a1: i8) -> Vec<i8> {
    vec![a1; (a0) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect()
}

fn f13(a0: &mut Vec<i8>, a1: usize) {
    a0.pop();
    a0.resize((a1) as usize, 0);
    a0.push(0)
}

fn f19(a0: Vec<i8>) -> usize {
    (a0.len() - 1)
}

fn f22(a0: Vec<i8>) -> bool {
    a0.len() <= 1
}

fn f23() -> Vec<i8> {
    vec![0]
}

fn f24(a0: &mut Vec<i8>) {
    a0.clear();
    a0.push(0)
}

fn f41(a0: &mut Vec<i8>, a1: i8) {
    a0.pop();
    a0.push(a1);
    a0.push(0)
}

fn f25(a0: &mut Vec<i8>) {
    a0.shrink_to_fit()
}

fn f27(a0: Vec<i8>) -> Vec<i8> {
    a0
}

fn f28(a0: Ptr<Vec<i8>>) -> Vec<i8> {
    a0.with_mut(|__v| std::mem::replace(__v, vec![0]))
}

fn f29(a0: Ptr<Vec<i8>>, a1: Vec<i8>) -> LvalueRef<Vec<i8>> {
    let __value: Vec<i8> = a1;
    a0.write(__value);
    a0.bind_lvalue()
}

fn f30(a0: Ptr<Vec<i8>>, a1: Ptr<Vec<i8>>) -> LvalueRef<Vec<i8>> {
    a0.write(move_constructed(&a1));
    a0.bind_lvalue()
}

fn f31(a0: Vec<i8>, a1: Ptr<i8>) -> bool {
    a1.with_c_str(|__s| a0[..a0.len().saturating_sub(1)] != *__s)
}

fn f32(a0: Vec<i8>, a1: Ptr<i8>, a2: usize) -> usize {
    let __hay = &a0[..a0.len().saturating_sub(1)];
    a1.with_c_str(|__needle| {
        (a2..=__hay.len().saturating_sub(__needle.len()))
            .find(|&__i| __hay[__i..].starts_with(__needle))
            .unwrap_or(usize::MAX)
    })
}

// The digits, and the terminator.
fn f33(a0: i32) -> Vec<i8> {
    a0.format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as i8)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f34(a0: i64) -> Vec<i8> {
    a0.format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as i8)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f35(a0: i64) -> Vec<i8> {
    a0.format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as i8)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f36(a0: u32) -> Vec<i8> {
    a0.format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as i8)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f37(a0: u64) -> Vec<i8> {
    a0.format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as i8)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f38(a0: u64) -> Vec<i8> {
    a0.format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as i8)
        .chain([0])
        .collect::<Vec<_>>()
}

// As sprintf's %f.
fn f39(a0: f32) -> Vec<i8> {
    libcc2rs::format_c(b"%f", &[VaArg::Double(a0 as f64)])
        .into_iter()
        .map(|__b| __b as i8)
        .chain([0])
        .collect::<Vec<_>>()
}

fn f40(a0: f64) -> Vec<i8> {
    libcc2rs::format_c(b"%f", &[VaArg::Double(a0 as f64)])
        .into_iter()
        .map(|__b| __b as i8)
        .chain([0])
        .collect::<Vec<_>>()
}
