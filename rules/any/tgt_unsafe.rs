// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::unsafe_model::*;

fn t1() -> Option<Box<dyn std::any::Any>> {
    None
}

fn f1() -> Option<Box<dyn std::any::Any>> {
    None
}

fn f6(a0: &mut Option<Box<dyn std::any::Any>>) {
    *a0 = None
}

fn f8(a0: Option<Box<dyn std::any::Any>>) -> bool {
    a0.is_some()
}

unsafe fn f14<T1: ConstructibleFrom<T2, OrphanRuleMarker> + ZeroInitialization + 'static, T2>(
    a0: &mut Option<Box<dyn std::any::Any>>,
    a1: T2,
) -> &mut T1 {
    let mut __value = Box::new(T1::zero_init());
    <T1 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(&raw mut *__value, a1);
    *a0 = Some(__value);
    a0.as_mut().unwrap().downcast_mut::<T1>().unwrap()
}

unsafe fn f19<T1: 'static>(a0: *mut Option<Box<dyn std::any::Any>>) -> *mut T1 {
    match a0
        .as_mut()
        .and_then(|__a| __a.as_mut())
        .and_then(|__b| __b.downcast_mut::<T1>())
    {
        Some(__v) => __v as *mut T1,
        None => std::ptr::null_mut(),
    }
}

unsafe fn f27<T1: ConstructibleFrom<T2, OrphanRuleMarker> + ZeroInitialization + 'static, T2>(
    a0: T2,
) -> Option<Box<dyn std::any::Any>> {
    let mut __value = Box::new(T1::zero_init());
    <T1 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(&raw mut *__value, a0);
    Some(__value)
}
