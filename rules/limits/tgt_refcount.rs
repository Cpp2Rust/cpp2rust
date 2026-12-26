// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1<T1: NumericLimits + ByteRepr>(ret: Ptr<T1>) {
    ret.write(NumericLimits::max())
}

fn f2<T1: NumericLimits + ByteRepr>(ret: Ptr<T1>) {
    ret.write(NumericLimits::min())
}
