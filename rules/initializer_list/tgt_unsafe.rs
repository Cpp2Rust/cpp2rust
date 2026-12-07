// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1<T1>() -> UnsafeCxxInitializerList<T1> {
    UnsafeCxxInitializerList::new([])
}

fn t2() -> usize {
    0_usize
}

unsafe fn f1<T1>(a0: LvalueRef<Const<UnsafeCxxInitializerList<T1>>>) -> usize {
    UnsafeCxxInitializerList::size(a0)
}

fn f2<T1, const T2: usize>(a0: [T1; T2]) -> UnsafeCxxInitializerList<T1> {
    UnsafeCxxInitializerList::new(a0)
}
