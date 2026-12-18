// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1<T1>() -> *mut T1 {
    Default::default()
}

fn t2<T1>() -> T1 {
    unimplemented!()
}

unsafe fn f1<T1>(ret: *mut *mut T1, a0: *mut T1) {
    ret.write(a0)
}

fn f2<T1>(a0: *mut T1) -> *mut T1 {
    a0
}

fn f3<T1>(a0: *mut T1) -> *mut T1 {
    a0
}

unsafe fn f4<T1>(ret: *mut *mut T1, a0: LvalueRef<Const<*mut T1>>) {
    CopyConstructible::copy_constructor(ret, a0)
}
