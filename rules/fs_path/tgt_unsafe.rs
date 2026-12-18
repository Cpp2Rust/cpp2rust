// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> Vec<libc::c_char> {
    vec![0]
}

fn t2() -> Vec<libc::c_char> {
    vec![0]
}

unsafe fn f1(ret: *mut Vec<libc::c_char>, a0: *const libc::c_char) {
    let mut __v = ::std::ffi::CStr::from_ptr(a0)
        .to_bytes()
        .iter()
        .map(|&__b| __b as libc::c_char)
        .collect::<Vec<libc::c_char>>();
    __v.push(0);
    ret.write(__v)
}

unsafe fn f2(ret: *mut Vec<libc::c_char>, a0: LvalueRef<Const<Vec<libc::c_char>>>) {
    CopyConstructible::copy_constructor(ret, a0)
}
