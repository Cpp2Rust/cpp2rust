// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::unsafe_model::*;

fn t1() -> Option<Box<dyn std::any::Any>> {
    None
}

unsafe fn f1(ret: *mut Option<Box<dyn std::any::Any>>) {
    ret.write(None)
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
    *a0 = Some(new_object::<T1, _, _>(a1));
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
    ret: *mut Option<Box<dyn std::any::Any>>,
    a0: T2,
) {
    ret.write(Some(new_object::<T1, _, _>(a0)))
}
