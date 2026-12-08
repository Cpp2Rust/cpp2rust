// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1>() -> CxxInitializerList<T1> {
    CxxInitializerList::zero_init()
}

fn f1<T1: 'static>(a0: LvalueRef<Const<CxxInitializerList<T1>>>) -> usize {
    CxxInitializerList::size(a0)
}

fn f2<T1, const T2: usize>(a0: [T1; T2]) -> CxxInitializerList<T1> {
    CxxInitializerList::new(a0)
}
