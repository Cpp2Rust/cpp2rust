// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1<T1>() -> Vec<T1> {
    Default::default()
}

fn t2() -> usize {
    0_usize
}

fn f1<T1>(a0: Vec<T1>) -> usize {
    a0.len()
}

fn f2<T1, const T2: usize>(a0: [T1; T2]) -> Vec<T1> {
    Vec::from(a0)
}
