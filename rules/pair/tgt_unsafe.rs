// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1: DefaultConstructibleUnsafe, T2: DefaultConstructibleUnsafe>() -> (T1, T2) {
    (<T1>::default_constructed(), <T2>::default_constructed())
}

fn t2<T1>() -> T1 {
    unimplemented!()
}

fn t3<T1, T2>() -> T2 {
    unimplemented!()
}

fn f2<T1: Clone, T2: Clone>(a0: (T1, T2)) -> (T1, T2) {
    a0.clone()
}
fn f7<T1, T2>(a0: T1, a1: T2) -> (T1, T2) {
    (a0, a1)
}
fn f9<T1, T2>(a0: T1, a1: T2) -> (T1, T2) {
    (a0, a1)
}
fn f10<T1, T2>(a0: T1, a1: T2) -> (T1, T2) {
    (a0, a1)
}

unsafe fn f12<T1, T2>(a0: &mut (T1, T2)) -> (T1, T2) {
    (cpp_move_unsafe!(&mut a0.0), cpp_move_unsafe!(&mut a0.1))
}

fn f13<T1: Clone, T2: Clone>(a0: &mut (T1, T2), a1: (T1, T2)) -> &mut (T1, T2) {
    *a0 = a1.clone();
    a0
}

unsafe fn f14<'a, T1: MoveConstructibleUnsafe, T2: MoveConstructibleUnsafe>(a0: &'a mut (T1, T2), a1: &mut (T1, T2)) -> &'a mut (T1, T2) {
    *a0 = (
        move_constructed_unsafe(&raw mut (*a1).0),
        move_constructed_unsafe(&raw mut (*a1).1),
    );
    a0
}

fn f15<T1, T2>(a0: (T1, T2)) -> T2 {
    a0.1
}

fn f16<T1, T2>(a0: (T1, T2)) -> T1 {
    a0.0
}

fn f17<const T1: usize, T2, T3>(a0: &mut (T2, T3)) -> *mut <(T2, T3) as TupleElement<T1>>::Type
where
    (T2, T3): TupleElement<T1>,
{
    &mut *a0.get_mut::<T1>()
}

fn f19<const T1: usize, T2, T3>(a0: &(T2, T3)) -> *const <(T2, T3) as TupleElement<T1>>::Type
where
    (T2, T3): TupleElement<T1>,
{
    &*a0.get::<T1>()
}

fn f21<const T1: usize, T2, T3>(a0: &mut (T2, T3)) -> *mut <(T2, T3) as TupleElement<T1>>::Type
where
    (T2, T3): TupleElement<T1>,
{
    &mut *a0.get_mut::<T1>()
}

unsafe fn f23<T1: CppFromUnsafe<T3>, T2: CppFromUnsafe<T4>, T3, T4>(a0: &mut (T3, T4)) -> (T1, T2) {
    (T1::cpp_from_move(&mut a0.0), T2::cpp_from_move(&mut a0.1))
}

unsafe fn f24<T1: CppFromUnsafe<T3>, T2: CppFromUnsafe<T4>, T3, T4>(a0: &(T3, T4)) -> (T1, T2) {
    (T1::cpp_from(&a0.0), T2::cpp_from(&a0.1))
}

unsafe fn f25<'a, T1: CppFromUnsafe<T3>, T2: CppFromUnsafe<T4>, T3, T4>(a0: &'a mut (T1, T2), a1: &(T3, T4)) -> &'a mut (T1, T2) {
    *a0 = (T1::cpp_from(&a1.0), T2::cpp_from(&a1.1));
    a0
}

unsafe fn f26<'a, T1: CppFromUnsafe<T3>, T2: CppFromUnsafe<T4>, T3, T4>(a0: &'a mut (T1, T2), a1: &mut (T3, T4)) -> &'a mut (T1, T2) {
    *a0 = (T1::cpp_from_move(&mut a1.0), T2::cpp_from_move(&mut a1.1));
    a0
}

fn f27<const T1: usize, T2, T3>(a0: &(T2, T3)) -> *const <(T2, T3) as TupleElement<T1>>::Type
where
    (T2, T3): TupleElement<T1>,
{
    &*a0.get::<T1>()
}

fn f28<T1: PartialEq, T2: PartialEq>(a0: (T1, T2), a1: (T1, T2)) -> bool {
    a0 != a1
}

fn f29<T1: PartialOrd, T2: PartialOrd>(a0: (T1, T2), a1: (T1, T2)) -> bool {
    a0 < a1
}

fn f30<T1: PartialOrd, T2: PartialOrd>(a0: (T1, T2), a1: (T1, T2)) -> bool {
    a0 <= a1
}

fn f31<T1: PartialOrd, T2: PartialOrd>(a0: (T1, T2), a1: (T1, T2)) -> bool {
    a0 > a1
}

fn f32<T1: PartialOrd, T2: PartialOrd>(a0: (T1, T2), a1: (T1, T2)) -> bool {
    a0 >= a1
}
