extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fn_0(mut v: Vec<libc::c_char>) -> Vec<libc::c_char> {
    return {
        let mut __tmp2 = (v).clone();
        __tmp2.pop();
        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
            c" str".as_ptr(),
            (0..).position(|i| *c" str".as_ptr().add(i) == 0).unwrap(),
        ));
        __tmp2.push(0);
        __tmp2
    };
}
pub unsafe fn fn2_1(v: *const Vec<libc::c_char>) -> *const Vec<libc::c_char> {
    return v;
}
pub unsafe fn log_to_2(
    mut out: *mut ::libc::FILE,
    mut fmt: *const libc::c_char,
    mut args_2: *const libc::c_char,
    mut args_3: i32,
) {
    (unsafe {
        libc::fprintf(
            out as *mut ::libc::FILE,
            fmt as *const libc::c_char,
            (args_2),
            (args_3),
        )
    });
}
pub unsafe fn log_to_3(mut out: *mut ::libc::FILE, mut fmt: *const libc::c_char, mut args: i32) {
    (unsafe { libc::fprintf(out as *mut ::libc::FILE, fmt as *const libc::c_char, (args)) });
}
pub unsafe fn log_fmt_4(mut fmt: *const libc::c_char, mut v: i32) {
    (unsafe { libc::printf(fmt as *const libc::c_char, (v)) });
}
pub unsafe fn put_5(out: *mut ::libc::FILE, mut s: *const libc::c_char) {
    libc::fputs(s, (out));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe {
        libc::fprintf(
            libcc2rs::stdout_unsafe() as *mut ::libc::FILE,
            c"%s\n".as_ptr() as *const libc::c_char,
            (c"fprintf stdout".as_ptr()),
        )
    });
    (unsafe {
        libc::fprintf(
            libcc2rs::stdout_unsafe() as *mut ::libc::FILE,
            c"%d %u %ld\n".as_ptr() as *const libc::c_char,
            (1),
            (2_u32),
            (3_i64),
        )
    });
    (unsafe {
        libc::fprintf(
            libcc2rs::stdout_unsafe() as *mut ::libc::FILE,
            c"hello world".as_ptr() as *const libc::c_char,
        )
    });
    let mut in_: *mut ::libc::FILE = libcc2rs::stdin_unsafe();
    assert!(!((in_).is_null()));
    (unsafe {
        libc::printf(
            c"%s\n".as_ptr() as *const libc::c_char,
            (c"printf".as_ptr()),
        )
    });
    (unsafe { libc::printf(c"hello world".as_ptr() as *const libc::c_char) });
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"a string".as_ptr(),
        (0..)
            .take_while(|&i| *c"a string".as_ptr().add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    (unsafe { libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (s.as_mut_ptr())) });
    (unsafe {
        libc::printf(
            c"%s\n".as_ptr() as *const libc::c_char,
            ((unsafe {
                fn_0(
                    std::slice::from_raw_parts(
                        c"foo".as_ptr(),
                        (0..).take_while(|&i| *c"foo".as_ptr().add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                )
            })
            .as_ptr()),
        )
    });
    (unsafe {
        libc::printf(
            c"%s\n".as_ptr() as *const libc::c_char,
            ((*(unsafe { fn2_1(&s) })).as_ptr()),
        )
    });
    (unsafe {
        log_to_2(
            libcc2rs::stdout_unsafe(),
            c"%s %d\n".as_ptr(),
            c"runtime".as_ptr(),
            4,
        )
    });
    (unsafe { log_to_3(libcc2rs::stderr_unsafe(), c"%d\n".as_ptr(), 5) });
    (unsafe { log_fmt_4(c"%d\n".as_ptr(), 6) });
    (unsafe {
        libc::printf(
            c"{} %ju %jd\n".as_ptr() as *const libc::c_char,
            (5_u64),
            (-6_i32 as i64),
        )
    });
    let mut fp: *mut ::libc::FILE = libcc2rs::stdout_unsafe();
    (unsafe { put_5(&mut (*fp), c"value\n".as_ptr()) });
    let mut bytes: *const libc::c_char = c"\xe9\xc3\xa9".as_ptr();
    (unsafe {
        libc::printf(
            c"\xff%s|%c|%.1s|%5s\n".as_ptr() as *const libc::c_char,
            (bytes),
            ((*bytes.offset((0) as isize)) as i32),
            (bytes.offset((1) as isize)),
            (bytes),
        )
    });
    (unsafe {
        libc::fprintf(
            libcc2rs::stderr_unsafe() as *mut ::libc::FILE,
            c"\xff%s\n".as_ptr() as *const libc::c_char,
            (bytes),
        )
    });
    (unsafe { libc::printf(c"no newline, ".as_ptr() as *const libc::c_char) });
    (unsafe { put_5(&mut (*fp), c"then fputs\n".as_ptr()) });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
