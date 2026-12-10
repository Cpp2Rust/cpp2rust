#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct record {
    pub name: *mut libc::c_char,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut d: *mut libc::c_char = c_strdup((c"hello".as_ptr().cast_mut()).cast_const());
    assert!((!(({ d }).is_null())));
    assert!(
        ((libc::strcmp(
            ({ d }).cast_const(),
            (c"hello".as_ptr().cast_mut()).cast_const()
        )) == (0))
    );
    c_free(({ d } as *mut ::libc::c_void));
    let mut p: *const libc::c_char = (c"world".as_ptr().cast_mut()).cast_const();
    let mut buf: [libc::c_char; 4] = [
        (('a' as i32) as libc::c_char),
        (('b' as i32) as libc::c_char),
        (('c' as i32) as libc::c_char),
        (('\0' as i32) as libc::c_char),
    ];
    let mut d2: *mut libc::c_char = c_strdup({ p });
    assert!((!(({ d2 }).is_null())));
    assert!(((libc::strcmp(({ d2 }).cast_const(), { p })) == (0)));
    c_free(({ d2 } as *mut ::libc::c_void));
    let mut d3: *mut libc::c_char = c_strdup((buf.as_mut_ptr()).cast_const());
    assert!((!(({ d3 }).is_null())));
    assert!(((libc::strcmp(({ d3 }).cast_const(), (buf.as_mut_ptr()).cast_const())) == (0)));
    c_free(({ d3 } as *mut ::libc::c_void));
    let mut d4: *mut libc::c_char = std::ptr::null_mut();
    d4 = c_strdup({ p });
    assert!((!(({ d4 }).is_null())));
    assert!(((libc::strcmp(({ d4 }).cast_const(), { p })) == (0)));
    c_free(({ d4 } as *mut ::libc::c_void));
    let mut rec: record = record {
        name: std::ptr::null_mut(),
    };
    let mut r: *mut record = (&mut rec as *mut record);
    (*{ r }).name = c_strdup({ p });
    assert!((!(({ (*{ r }).name }).is_null())));
    assert!(((libc::strcmp(({ (*{ r }).name }).cast_const(), { p })) == (0)));
    c_free(({ (*{ r }).name } as *mut ::libc::c_void));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
