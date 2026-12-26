// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::unsafe_model::*;

fn t1<T1>() -> Option<Box<T1>> {
    None
}

fn t2<T1>() -> Option<Box<[T1]>> {
    None
}

fn t3<T1>() -> *mut T1 {
    ::std::ptr::null_mut()
}

fn t4<T1>() -> *mut T1 {
    ::std::ptr::null_mut()
}

unsafe fn f1<T1: CppArray<T2>, T2: DefaultConstructible>(ret: *mut Option<Box<[T2]>>, a0: usize) {
    ret.write(Some(
        (0..a0)
            .map(|_| <T2>::default_constructed())
            .collect::<Box<[_]>>(),
    ))
}
fn f2<T1>(a0: &mut Option<Box<T1>>) -> *mut T1 {
    a0.as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut T1)
}
unsafe fn f3<T1>(ret: *mut Option<Box<T1>>, a0: *mut T1) {
    ret.write(Some(Box::from_raw(a0)))
}
unsafe fn f4<T1>(ret: *mut Option<Box<T1>>, a0: *mut T1) {
    ret.write(Some(Box::from_raw(a0)))
}
unsafe fn f5<T1>(a0: &mut Option<Box<T1>>, a1: *mut T1) {
    *a0 = if a1.is_null() {
        None
    } else {
        Some(Box::from_raw(a1))
    }
}
unsafe fn f6<T1>(a0: &mut Option<Box<T1>>, a1: *mut T1) {
    *a0 = Some(Box::from_raw(a1))
}
fn f7<T1>(a0: &mut Option<Box<[T1]>>) -> *mut T1 {
    a0.as_deref_mut()
        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr())
}

unsafe fn f8<T1: ConstructibleFrom<T2, OrphanRuleMarker> + ZeroInitialization, T2>(
    ret: *mut Option<Box<T1>>,
    a0: T2,
) {
    ret.write(Some(new_object::<T1, _, _>(a0)))
}

fn f9<T1>(a0: &mut Option<Box<[T1]>>) {
    *a0 = None
}

fn f16<T1>(a0: &mut Option<Box<T1>>) {
    *a0 = None
}

unsafe fn f10<T1>(ret: *mut Option<Box<T1>>) {
    ret.write(None)
}

unsafe fn f11<T1>(ret: *mut Option<Box<[T1]>>) {
    ret.write(None)
}

unsafe fn f12<T1>(ret: *mut Option<Box<T1>>, a0: &mut Option<Box<T1>>) {
    ret.write(a0.take())
}

unsafe fn f13<T1>(ret: *mut Option<Box<[T1]>>, a0: &mut Option<Box<[T1]>>) {
    ret.write(a0.take())
}

fn f14<'a, T1>(a0: &'a mut Option<Box<T1>>, a1: &mut Option<Box<T1>>) -> &'a mut Option<Box<T1>> {
    *a0 = a1.take();
    a0
}

fn f15<'a, T1>(
    a0: &'a mut Option<Box<[T1]>>,
    a1: &mut Option<Box<[T1]>>,
) -> &'a mut Option<Box<[T1]>> {
    *a0 = a1.take();
    a0
}

fn f17<T1>(a0: &mut Option<Box<T1>>) -> *mut T1 {
    a0.as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const T1 as *mut T1)
}

fn f18<T1>(a0: &mut Option<Box<T1>>) -> *mut T1 {
    a0.as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const T1 as *mut T1)
}

unsafe fn f19<T1>(a0: &mut Option<Box<[T1]>>, a1: usize) -> *mut T1 {
    a0.as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut T1)
        .add(a1)
}

fn f20<T1>(a0: &mut Option<Box<T1>>) -> bool {
    a0.is_none()
}

fn f21<T1>(a0: &mut Option<Box<T1>>) -> bool {
    a0.is_some()
}
