// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn f2<T1>(a0: RvalueRef<T1>) -> RvalueRef<T1> {
    a0
}

fn f3<T1>(a0: LvalueRef<T1>) -> LvalueRef<T1> {
    a0
}

fn f5<T1>(a0: RvalueRef<T1>) -> RvalueRef<T1> {
    a0
}

fn f6<T1>(a0: LvalueRef<Const<T1>>) -> LvalueRef<Const<T1>> {
    a0
}

fn f7<T1, T2>(a0: RvalueRef<T2>) -> RvalueRef<T2> {
    a0
}
