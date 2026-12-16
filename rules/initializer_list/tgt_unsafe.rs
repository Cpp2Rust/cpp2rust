// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

unsafe fn t1<T1>() -> CxxInitializerList<T1> {
    ZeroInitialization::zero_init()
}

fn t2() -> usize {
    0_usize
}

unsafe fn f1<T1>(a0: LvalueRef<Const<CxxInitializerList<T1>>>) -> usize {
    CxxInitializerList::size(a0)
}

fn f2<T1, const T2: usize>(a0: *const [T1; T2]) -> CxxInitializerList<T1> {
    CxxInitializerList::new(a0 as *const T1, T2)
}

unsafe fn f3<T1>(a0: LvalueRef<Const<CxxInitializerList<T1>>>) -> *const T1 {
    CxxInitializerList::begin(a0)
}

unsafe fn f4<T1>(a0: LvalueRef<Const<CxxInitializerList<T1>>>) -> *const T1 {
    CxxInitializerList::end(a0)
}
