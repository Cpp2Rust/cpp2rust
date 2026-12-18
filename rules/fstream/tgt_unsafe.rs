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

unsafe fn f1(ret: *mut ::std::fs::File, a0: *const libc::c_char) {
    use ::std::os::unix::ffi::OsStrExt;
    ret.write(
        ::std::fs::File::create(::std::ffi::OsStr::from_bytes(
            ::std::ffi::CStr::from_ptr(a0).to_bytes(),
        ))
        .unwrap(),
    )
}

unsafe fn f2(ret: *mut *mut ::std::fs::File, a0: *mut ::std::fs::File) {
    ret.write(a0)
}

unsafe fn f3(ret: *mut *mut ::std::fs::File, a0: LvalueRef<::std::fs::File>) {
    ret.write(a0.as_ptr())
}

fn f4(a0: *const ::std::fs::File) -> *mut ::std::fs::File {
    (a0 as *mut ::std::fs::File)
}
unsafe fn f5(ret: *mut ::std::fs::File, a0: *const libc::c_char) {
    use ::std::os::unix::ffi::OsStrExt;
    ret.write(
        ::std::fs::File::open(::std::ffi::OsStr::from_bytes(
            ::std::ffi::CStr::from_ptr(a0).to_bytes(),
        ))
        .unwrap(),
    )
}

unsafe fn f6(ret: *mut ::std::fs::File, a0: ::std::fs::File) {
    ret.write(a0.try_clone().unwrap())
}

unsafe fn f7(ret: *mut *mut ::std::fs::File, a0: *mut ::std::fs::File) {
    ret.write(a0)
}

unsafe fn f8(ret: *mut *mut ::std::fs::File, a0: *mut ::std::fs::File) {
    ret.write(a0)
}
