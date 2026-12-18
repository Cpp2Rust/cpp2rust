// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> Vec<i8> {
    vec![0]
}

fn t2() -> Vec<i8> {
    vec![0]
}

fn f1(ret: Ptr<Vec<i8>>, a0: Ptr<i8>) {
    let mut __v = Vec::new();
    a0.with_c_str(|__s| __v.extend_from_slice(__s));
    __v.push(0);
    ret.write(__v)
}

fn f2(ret: Ptr<Vec<i8>>, a0: LvalueRef<Const<Vec<i8>>>) {
    CopyConstructible::copy_constructor(ret, a0)
}
