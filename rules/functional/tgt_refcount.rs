// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn f1<T1: ByteRepr>(a0: LvalueRef<T1>) -> Ptr<T1> {
    a0.as_pointer()
}

fn f2<T1: ByteRepr>(a0: Ptr<T1>) -> LvalueRef<T1> {
    ReferenceBinding::bind_lvalue(a0)
}

fn f3<T1: ByteRepr>(a0: Ptr<T1>) -> LvalueRef<T1> {
    ReferenceBinding::bind_lvalue(a0)
}
