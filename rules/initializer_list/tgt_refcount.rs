// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1: ByteRepr>() -> CxxInitializerList<T1> {
    CxxInitializerList::zero_init()
}

fn f1<T1: ByteRepr>(a0: LvalueRef<Const<CxxInitializerList<T1>>>) -> usize {
    CxxInitializerList::size(a0)
}

fn f2<T1: ByteRepr, const T2: usize>(a0: Ptr<T1>) -> CxxInitializerList<T1> {
    CxxInitializerList::new(a0, T2)
}

fn f3<T1: ByteRepr>(a0: LvalueRef<Const<CxxInitializerList<T1>>>) -> Ptr<T1> {
    CxxInitializerList::begin(a0)
}

fn f4<T1: ByteRepr>(a0: LvalueRef<Const<CxxInitializerList<T1>>>) -> Ptr<T1> {
    CxxInitializerList::end(a0)
}

fn f5<T1: ByteRepr>(
    ret: Ptr<CxxInitializerList<T1>>,
    a0: LvalueRef<Const<CxxInitializerList<T1>>>,
) {
    CopyConstructible::copy_constructor(ret, a0)
}

fn f6<T1: ByteRepr>(ret: Ptr<CxxInitializerList<T1>>, a0: RvalueRef<CxxInitializerList<T1>>) {
    MoveConstructible::move_constructor(ret, a0)
}
