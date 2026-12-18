#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_stat_0() {
    let mut path: *const libc::c_char =
        (c"cpp2rust_stat_test.tmp".as_ptr().cast_mut()).cast_const();
    let mut fp: *mut ::libc::FILE = libc::fopen((path), ((c"wb".as_ptr().cast_mut()).cast_const()));
    assert!((!((fp).is_null())));
    libc::fputs(((c"hello".as_ptr().cast_mut()).cast_const()), (fp));
    assert!(((libc::fclose((fp))) == (0)));
    let mut st: ::libc::stat = std::mem::zeroed();
    assert!(((libc::stat((path), (&mut st as *mut ::libc::stat))) == (0)));
    assert!(((st.st_size) == (5 as ::libc::off_t)));
    assert!(
        ((*(((&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
            as *mut ::libc::time_t))
            > (0 as ::libc::time_t))
    );
    libc::unlink((path));
}
pub unsafe fn test_fstat_1() {
    let mut path: *const libc::c_char =
        (c"cpp2rust_fstat_test.tmp".as_ptr().cast_mut()).cast_const();
    let mut fp: *mut ::libc::FILE = libc::fopen((path), ((c"wb".as_ptr().cast_mut()).cast_const()));
    assert!((!((fp).is_null())));
    libc::fputs(((c"hello world".as_ptr().cast_mut()).cast_const()), (fp));
    libc::fflush((fp));
    let mut fd: i32 = libc::fileno((fp));
    let mut st: ::libc::stat = std::mem::zeroed();
    assert!(((libc::fstat((fd), (&mut st as *mut ::libc::stat))) == (0)));
    assert!(((st.st_size) == (11 as ::libc::off_t)));
    assert!(
        ((*(((&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
            as *mut ::libc::time_t))
            > (0 as ::libc::time_t))
    );
    assert!(((libc::fclose((fp))) == (0)));
    libc::unlink((path));
}
pub unsafe fn test_st_mtime_access_2() {
    let mut st: ::libc::stat = std::mem::zeroed();
    let mut sp: *mut ::libc::stat = (&mut st as *mut ::libc::stat);
    (*(((&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
        as *mut ::libc::time_t)) = (5 as ::libc::time_t);
    assert!(
        ((*(((&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
            as *mut ::libc::time_t))
            == (5 as ::libc::time_t))
    );
    (*(((&raw mut (*(sp as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
        as *mut ::libc::time_t)) = (6 as ::libc::time_t);
    assert!(
        ((*(((&raw mut (*(sp as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
            as *mut ::libc::time_t))
            == (6 as ::libc::time_t))
    );
    (*(((&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
        as *mut ::libc::time_t)) += (2 as ::libc::time_t);
    assert!(
        ((*(((&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
            as *mut ::libc::time_t))
            == (8 as ::libc::time_t))
    );
    (*(((&raw mut (*(sp as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
        as *mut ::libc::time_t)) -= (1 as ::libc::time_t);
    assert!(
        ((*(((&raw mut (*(sp as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
            as *mut ::libc::time_t))
            == (7 as ::libc::time_t))
    );
    (*(((&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
        as *mut ::libc::time_t))
        .postfix_inc();
    (*(((&raw mut (*(sp as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
        as *mut ::libc::time_t))
        .prefix_inc();
    assert!(
        ((*(((&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
            as *mut ::libc::time_t))
            == (9 as ::libc::time_t))
    );
    let mut mtime: *mut ::libc::time_t =
        (&mut (*(((&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
            as *mut ::libc::time_t)) as *mut ::libc::time_t);
    (*mtime) = (10 as ::libc::time_t);
    assert!(
        ((*(((&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
            as *mut ::libc::time_t))
            == (10 as ::libc::time_t))
    );
    let mut mtime_via_ptr: *mut ::libc::time_t =
        (&mut (*(((&raw mut (*(sp as *mut ::libc::stat)).st_mtime).bind_lvalue()).as_ptr()
            as *mut ::libc::time_t)) as *mut ::libc::time_t);
    (*mtime_via_ptr) = (11 as ::libc::time_t);
    assert!(((*mtime) == (11 as ::libc::time_t)));
    let mut copy: ::libc::time_t = (*(((&raw mut (*(sp as *mut ::libc::stat)).st_mtime)
        .bind_lvalue())
    .as_ptr() as *mut ::libc::time_t));
    assert!(((copy) == (11 as ::libc::time_t)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_stat_0();
    test_fstat_1();
    test_st_mtime_access_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
