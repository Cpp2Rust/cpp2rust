// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> ::std::fs::File {
    ::std::fs::File::open("").unwrap()
}

fn t2() -> ::std::fs::File {
    ::std::fs::File::open("").unwrap()
}

fn t3<T1>() -> *mut ::std::fs::File {
    ::std::ptr::null_mut()
}

fn t4() -> ::std::fs::File {
    ::std::fs::File::open("").unwrap()
}

fn t5() -> *mut ::std::fs::File {
    ::std::ptr::null_mut()
}

unsafe fn f1(a0: *const libc::c_char) -> ::std::fs::File {
    use ::std::os::unix::ffi::OsStrExt;
    ::std::fs::File::create(::std::ffi::OsStr::from_bytes(
        ::std::ffi::CStr::from_ptr(a0).to_bytes(),
    ))
    .unwrap()
}

fn f2(a0: *mut ::std::fs::File) -> *mut ::std::fs::File {
    a0
}

fn f3(a0: LvalueRef<::std::fs::File>) -> *mut ::std::fs::File {
    a0.as_ptr()
}

fn f4(a0: *const ::std::fs::File) -> *mut ::std::fs::File {
    (a0 as *mut ::std::fs::File)
}
unsafe fn f5(a0: *const libc::c_char) -> ::std::fs::File {
    use ::std::os::unix::ffi::OsStrExt;
    ::std::fs::File::open(::std::ffi::OsStr::from_bytes(
        ::std::ffi::CStr::from_ptr(a0).to_bytes(),
    ))
    .unwrap()
}

fn f6(a0: &::std::fs::File) -> ::std::fs::File {
    a0.try_clone().unwrap()
}

fn f7(a0: *mut ::std::fs::File) -> *mut ::std::fs::File {
    a0
}

fn f8(a0: *mut ::std::fs::File) -> *mut ::std::fs::File {
    a0
}
