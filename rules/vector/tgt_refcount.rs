// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t6<T1>() -> Ptr<bool> {
    Ptr::null()
}

fn t15<T1>() -> Ptr<bool> {
    Ptr::null()
}

fn t13<T1>() -> Ptr<T1> {
    Ptr::null()
}

fn t14<T1>() -> Ptr<T1> {
    Ptr::null()
}

fn f40<T1>(a0: Ptr<T1>) -> Ptr<T1> {
    a0.to_end()
}

fn f47(a0: Ptr<bool>) -> bool {
    a0.read()
}

fn f60<T1: ByteRepr>(a0: Ptr<Vec<T1>>, a1: RandomAccessIterator<T1>) -> RandomAccessIterator<T1> {
    a0.with_mut(|__v: &mut Vec<T1>| __v.remove(a1.index()));
    a1
}

fn f65<T1>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}

fn f66<T1>(a0: &mut Vec<T1>, a1: usize) -> &mut T1 {
    if a1 >= a0.len() {
        panic!("out of bounds access")
    }
    &mut a0[a1]
}

fn f68<T1>(a0: &mut Vec<T1>) -> &mut T1 {
    &mut a0[0]
}

fn f69<T1>(a0: &mut Vec<T1>) -> &mut T1 {
    let __n = a0.len() - 1;
    &mut a0[__n]
}

fn f72<T1>(a0: Ptr<T1>) -> RandomAccessIterator<T1> {
    a0.begin()
}

fn f73<T1: MoveConstructible + ZeroInitialization>(a0: &mut Vec<T1>, a1: Ptr<T1>) {
    let __a1 = move_constructed(&a1);
    a0.push(__a1)
}


fn f76<T1>(a0: Ptr<T1>) -> RandomAccessIterator<T1> {
    a0.end()
}

fn f77<T1: ByteRepr>(a0: &mut Vec<T1>, a1: RandomAccessIterator<T1>, a2: T1) -> RandomAccessIterator<T1> {
    a0.insert(a1.index(), a2);
    a1
}

fn f79<T1: ByteRepr>(a0: &mut Vec<T1>, a1: RandomAccessIterator<T1>, a2: T1) -> RandomAccessIterator<T1> {
    a0.insert(a1.index(), a2);
    a1
}

fn f92<T1: CppFrom<T4>, T2, T3: CppInputIterator<T4>, T4: ByteRepr>(a0: T3, a1: T3) -> Vec<T1> {
    let mut __v = Vec::new();
    let mut __it = a0;
    while __it != a1 {
        __v.push(T1::cpp_from(__it.iter_deref()));
        __it.iter_inc();
    }
    __v
}

fn f93<T1>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}

fn f95<T1>(a0: Ptr<T1>) -> RandomAccessIterator<T1> {
    a0.begin()
}

fn f96<T1>(a0: Ptr<T1>) -> RandomAccessIterator<T1> {
    a0.end()
}

fn f97<T1: ByteRepr>(a0: Ptr<Vec<T1>>, a1: Ptr<Vec<T1>>) {
    a0.swap_with(&a1, |__v| __v.with_mut(std::mem::take))
}

fn f98<T1>(a0: &Vec<T1>, a1: usize) -> &T1 {
    if a1 >= a0.len() {
        panic!("out of bounds access")
    }
    &a0[a1]
}

fn f99<T1>(a0: &Vec<T1>) -> &T1 {
    let __n = a0.len() - 1;
    &a0[__n]
}

fn f101<T1: CppFrom<T4> + ByteRepr, T2, T3: CppInputIterator<T4>, T4: ByteRepr>(
    a0: Ptr<Vec<T1>>,
    a1: RandomAccessIterator<T1>,
    a2: T3,
    a3: T3,
) -> RandomAccessIterator<T1> {
    let start_idx = a1.index();
    let mut temp_vec: Vec<T1> = Vec::new();
    let mut __it = a2;
    while __it != a3 {
        temp_vec.push(T1::cpp_from(__it.iter_deref()));
        __it.iter_inc();
    }
    a0.with_mut(|v: &mut Vec<T1>| {
        v.splice(start_idx..start_idx, temp_vec);
    });
    a1
}

fn f103<'a, T1>(a0: &'a mut Vec<T1>, a1: Ptr<Vec<T1>>) -> &'a mut Vec<T1>
where
    Vec<T1>: MoveConstructible + ZeroInitialization,
{
    *a0 = move_constructed(&a1);
    a0
}

fn f104<T1>(a0: Ptr<T1>) -> RandomAccessIterator<T1> {
    a0.end()
}

fn f105<T1>(a0: &mut Vec<T1>, a1: Vec<T1>) -> &mut Vec<T1> {
    *a0 = a1;
    a0
}

fn f115<T1: Clone + ByteRepr>(a0: &mut Vec<T1>, a1: RandomAccessIterator<T1>, a2: usize, a3: T1) -> RandomAccessIterator<T1> {
    let __off = a1.index();
    a0.splice(__off..__off, std::iter::repeat_n(a3, a2));
    a1
}

fn f116<T1: ByteRepr>(a0: &mut Vec<T1>, a1: RandomAccessIterator<T1>, a2: Vec<T1>) -> RandomAccessIterator<T1> {
    let __off = a1.index();
    a0.splice(__off..__off, a2);
    a1
}

fn f118<T1>(a0: Ptr<bool>, a1: usize) -> Ptr<bool> {
    a0.offset(a1 as isize)
}

fn f119(a0: Ptr<bool>, a1: bool) -> Ptr<bool> {
    a0.write(a1);
    a0
}

fn f120(a0: Ptr<bool>, a1: bool) -> Ptr<bool> {
    a0.write(a1);
    a0
}

fn f121(a0: Ptr<bool>, a1: Ptr<bool>) -> Ptr<bool> {
    a0.write(a1.read());
    a0
}

fn f114<T1>(a0: &mut Vec<T1>, init: T1) -> &mut T1 {
    a0.push(init);
    let __n = a0.len() - 1;
    &mut a0[__n]
}

fn f108<T1>(a0: Ptr<Vec<T1>>) -> Vec<T1>
where
    Vec<T1>: MoveConstructible + ZeroInitialization,
{
    move_constructed(&a0)
}
