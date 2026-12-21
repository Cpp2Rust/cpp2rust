#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn my_alternative_fread_0(
    mut p: *mut libc::c_char,
    mut n: usize,
    mut m: usize,
    mut f: *mut ::libc::c_void,
) -> usize {
    return 22_usize;
}
pub unsafe fn my_alternative_fwrite_1(
    mut p: *const libc::c_char,
    mut n: usize,
    mut m: usize,
    mut f: *mut ::libc::c_void,
) -> usize {
    return 33_usize;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut fn1: Option<unsafe fn(*mut ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize> =
        Some(c_fread as unsafe fn(*mut ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize);
    assert!(
        ((fn1)
            == (Some(
                c_fread as unsafe fn(*mut ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize
            )))
    );
    assert!((!((fn1).is_none())));
    let mut fn2: Option<unsafe fn(*mut libc::c_char, usize, usize, *mut ::libc::c_void) -> usize> =
        std::mem::transmute::<
            Option<unsafe fn(*mut ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize>,
            Option<unsafe fn(*mut libc::c_char, usize, usize, *mut ::libc::c_void) -> usize>,
        >(Some(
            c_fread as unsafe fn(*mut ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize,
        ));
    assert!(
        ((fn1)
            == (std::mem::transmute::<
                Option<unsafe fn(*mut libc::c_char, usize, usize, *mut ::libc::c_void) -> usize>,
                Option<unsafe fn(*mut ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize>,
            >(fn2)))
    );
    let mut f3: Option<unsafe fn(*mut ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize> =
        std::mem::transmute::<
            Option<unsafe fn(*mut libc::c_char, usize, usize, *mut ::libc::c_void) -> usize>,
            Option<unsafe fn(*mut ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize>,
        >(Some(
            my_alternative_fread_0
                as unsafe fn(*mut libc::c_char, usize, usize, *mut ::libc::c_void) -> usize,
        ));
    assert!(
        (((f3).unwrap()(std::ptr::null_mut(), 0_usize, 0_usize, std::ptr::null_mut(),))
            == (22_usize))
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut stream: *mut ::libc::FILE = libc::fopen((c"/dev/zero".as_ptr()), (c"rb".as_ptr()));
        assert!((!((stream).is_null())));
        let mut buf: [libc::c_char; 16] = [(0 as libc::c_char); 16];
        {
            let mut __tmp_0 = { (buf.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = (__tmp_0) as *mut u8;
            for offset in 0..(::std::mem::size_of::<[libc::c_char; 16]>()) {
                *byte_0.offset(offset as isize) = (('X' as libc::c_char) as i32) as u8;
            }
            (__tmp_0)
        };
        let mut n: usize = c_fread(
            (buf.as_mut_ptr() as *mut ::libc::c_void),
            (1_usize),
            (10_usize),
            (stream),
        );
        assert!(((n) == (10_usize)));
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (10)) {
                'for_body: {
                    assert!(((buf[(i) as usize] as i32) == (0)));
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = 10;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    assert!(((buf[(i) as usize] as i32) == (('X' as libc::c_char) as i32)));
                }
                i.prefix_inc();
            }
        }
        libc::fclose((stream));
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut stream: *mut ::libc::FILE = libc::fopen((c"/dev/zero".as_ptr()), (c"rb".as_ptr()));
        assert!((!((stream).is_null())));
        let mut buf: [libc::c_char; 16] = [(0 as libc::c_char); 16];
        {
            let mut __tmp_1 = { (buf.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = (__tmp_1) as *mut u8;
            for offset in 0..(::std::mem::size_of::<[libc::c_char; 16]>()) {
                *byte_0.offset(offset as isize) = (('X' as libc::c_char) as i32) as u8;
            }
            (__tmp_1)
        };
        let mut n: usize = (fn1).unwrap()(
            (buf.as_mut_ptr() as *mut ::libc::c_void),
            1_usize,
            10_usize,
            stream,
        );
        assert!(((n) == (10_usize)));
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (10)) {
                'for_body: {
                    assert!(((buf[(i) as usize] as i32) == (0)));
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = 10;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    assert!(((buf[(i) as usize] as i32) == (('X' as libc::c_char) as i32)));
                }
                i.prefix_inc();
            }
        }
        libc::fclose((stream));
    }
    let mut gn1: Option<
        unsafe fn(*const ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize,
    > = Some(
        c_fwrite as unsafe fn(*const ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize,
    );
    assert!(
        ((gn1)
            == (Some(
                c_fwrite
                    as unsafe fn(*const ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize
            )))
    );
    assert!((!((gn1).is_none())));
    let mut gn2: Option<
        unsafe fn(*const libc::c_char, usize, usize, *mut ::libc::c_void) -> usize,
    > = std::mem::transmute::<
        Option<unsafe fn(*const ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize>,
        Option<unsafe fn(*const libc::c_char, usize, usize, *mut ::libc::c_void) -> usize>,
    >(Some(
        c_fwrite as unsafe fn(*const ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize,
    ));
    assert!(
        ((gn1)
            == (std::mem::transmute::<
                Option<unsafe fn(*const libc::c_char, usize, usize, *mut ::libc::c_void) -> usize>,
                Option<unsafe fn(*const ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize>,
            >(gn2)))
    );
    let mut g3: Option<unsafe fn(*const ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize> =
        std::mem::transmute::<
            Option<unsafe fn(*const libc::c_char, usize, usize, *mut ::libc::c_void) -> usize>,
            Option<unsafe fn(*const ::libc::c_void, usize, usize, *mut ::libc::FILE) -> usize>,
        >(Some(
            my_alternative_fwrite_1
                as unsafe fn(*const libc::c_char, usize, usize, *mut ::libc::c_void) -> usize,
        ));
    assert!(
        (((g3).unwrap()(std::ptr::null(), 0_usize, 0_usize, std::ptr::null_mut(),)) == (33_usize))
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut stream: *mut ::libc::FILE = libc::fopen((c"/dev/null".as_ptr()), (c"wb".as_ptr()));
        assert!((!((stream).is_null())));
        let mut buf: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        {
            let mut __tmp_2 = { (buf.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = (__tmp_2) as *mut u8;
            for offset in 0..(::std::mem::size_of::<[libc::c_char; 10]>()) {
                *byte_0.offset(offset as isize) = (('Y' as libc::c_char) as i32) as u8;
            }
            (__tmp_2)
        };
        let mut n: usize = c_fwrite(
            (buf.as_mut_ptr() as *const ::libc::c_void),
            (1_usize),
            (10_usize),
            (stream),
        );
        assert!(((n) == (10_usize)));
        libc::fclose((stream));
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut stream: *mut ::libc::FILE = libc::fopen((c"/dev/null".as_ptr()), (c"wb".as_ptr()));
        assert!((!((stream).is_null())));
        let mut buf: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        {
            let mut __tmp_3 = { (buf.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = (__tmp_3) as *mut u8;
            for offset in 0..(::std::mem::size_of::<[libc::c_char; 10]>()) {
                *byte_0.offset(offset as isize) = (('Y' as libc::c_char) as i32) as u8;
            }
            (__tmp_3)
        };
        let mut n: usize = (gn1).unwrap()(
            (buf.as_mut_ptr() as *const ::libc::c_void),
            1_usize,
            10_usize,
            stream,
        );
        assert!(((n) == (10_usize)));
        libc::fclose((stream));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
