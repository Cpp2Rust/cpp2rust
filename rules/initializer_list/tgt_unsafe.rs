// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

unsafe fn t1<T1>() -> CxxInitializerList<T1> {
    ZeroInitialization::zero_init()
}

fn t2() -> usize {
    0_usize
}

unsafe fn f1<T1>(ret: *mut usize, a0: LvalueRef<Const<CxxInitializerList<T1>>>) {
    ret.write(CxxInitializerList::size(a0))
}

fn f2<T1, const T2: usize>(a0: *const T1) -> CxxInitializerList<T1> {
    CxxInitializerList::new(a0, T2)
}

unsafe fn f3<T1>(a0: LvalueRef<Const<CxxInitializerList<T1>>>) -> *const T1 {
    CxxInitializerList::begin(a0)
}

unsafe fn f4<T1>(a0: LvalueRef<Const<CxxInitializerList<T1>>>) -> *const T1 {
    CxxInitializerList::end(a0)
}

unsafe fn f5<T1>(ret: *mut CxxInitializerList<T1>, a0: LvalueRef<Const<CxxInitializerList<T1>>>) {
    CopyConstructible::copy_constructor(ret, a0)
}

unsafe fn f6<T1>(ret: *mut CxxInitializerList<T1>, a0: RvalueRef<CxxInitializerList<T1>>) {
    MoveConstructible::move_constructor(ret, a0)
}
