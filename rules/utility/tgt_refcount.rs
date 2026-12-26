// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f7<T1: ByteRepr>(a0: LvalueRef<Const<T1>>) -> LvalueRef<Const<T1>> {
    a0
}
