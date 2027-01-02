// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

unsafe fn t1<T1>() -> CxxInitializerList<T1> {
    ZeroInitialization::zero_init()
}

fn t2() -> usize {
    0_usize
}

fn f1<T1>(a0: &CxxInitializerList<T1>) -> usize {
    a0.size()
}

fn f2<T1, const T2: usize>(a0: *const T1) -> CxxInitializerList<T1> {
    CxxInitializerList::new(a0, T2)
}

fn f3<T1>(a0: &CxxInitializerList<T1>) -> *const T1 {
    a0.begin()
}

fn f4<T1>(a0: &CxxInitializerList<T1>) -> *const T1 {
    a0.end()
}
