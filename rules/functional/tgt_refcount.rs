// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn f1<T1: ByteRepr>(ret: Ptr<Ptr<T1>>, a0: Ptr<T1>) {
    ret.write(a0)
}

fn f2<T1>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}

fn f3<T1>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}

fn f4<T1: ByteRepr>(ret: Ptr<Ptr<T1>>, a0: LvalueRef<Const<Ptr<T1>>>) {
    CopyConstructible::copy_constructor(ret, a0)
}
