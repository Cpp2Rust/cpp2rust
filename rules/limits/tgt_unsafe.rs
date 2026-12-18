// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

unsafe fn f1<T1: NumericLimits>(ret: *mut T1) {
    ret.write(NumericLimits::max())
}

unsafe fn f2<T1: NumericLimits>(ret: *mut T1) {
    ret.write(NumericLimits::min())
}
