// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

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

fn f14<T1: Decay + 'static>(
    a0: &mut Option<Box<dyn std::any::Any>>,
    init: cpp_type!("std::decay_t<T1>", DecayT<T1>),
) -> LvalueRef<DecayT<T1>> {
    *a0 = Some(Box::new(init));
    a0.as_mut()
        .unwrap()
        .downcast_mut::<DecayT<T1>>()
        .unwrap()
        .bind_lvalue()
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

fn f27<T1: Decay + 'static>(
    init: cpp_type!("std::decay_t<T1>", DecayT<T1>),
) -> Option<Box<dyn std::any::Any>> {
    Some(Box::new(init))
}
