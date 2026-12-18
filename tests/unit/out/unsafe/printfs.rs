#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fn_0(__return: *mut Vec<libc::c_char>, v: ParameterObject<Vec<libc::c_char>>) {
    let v = (v.as_ptr() as *mut Vec<libc::c_char>);
    __return.write({
        let mut __tmp2 = ((*v).clone());
        __tmp2.pop();
        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
            (c" str".as_ptr()),
            (0..).position(|i| *(c" str".as_ptr()).add(i) == 0).unwrap(),
        ));
        __tmp2.push(0);
        __tmp2
    });
    return;
}
pub unsafe fn fn2_1(v: LvalueRef<Const<Vec<libc::c_char>>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let v = (v.as_ptr() as *const Vec<libc::c_char>);
    return LvalueRef::bind(v);
}
pub unsafe fn log_to_2(
    mut out: *mut ::libc::FILE,
    mut fmt: *const libc::c_char,
    mut args_2: *const libc::c_char,
    mut args_3: i32,
) {
    libc::fprintf(
        out as *mut ::libc::FILE,
        fmt as *const libc::c_char,
        (args_2),
        (args_3),
    );
}
pub unsafe fn log_to_3(mut out: *mut ::libc::FILE, mut fmt: *const libc::c_char, mut args: i32) {
    libc::fprintf(out as *mut ::libc::FILE, fmt as *const libc::c_char, (args));
}
pub unsafe fn log_fmt_4(mut fmt: *const libc::c_char, mut v: i32) {
    libc::printf(fmt as *const libc::c_char, (v));
}
pub unsafe fn put_5(out: LvalueRef<::libc::FILE>, mut s: *const libc::c_char) {
    let out = (out.as_ptr() as *mut ::libc::FILE);
    libc::fputs((s), (out));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::fprintf(
        (*((c_stdout_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE)) as *mut ::libc::FILE,
        c"%s\n".as_ptr() as *const libc::c_char,
        (c"fprintf stdout".as_ptr()),
    );
    libc::fprintf(
        (*((c_stdout_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE)) as *mut ::libc::FILE,
        c"%d %u %ld\n".as_ptr() as *const libc::c_char,
        (1),
        (2_u32),
        (3_i64),
    );
    libc::fprintf(
        (*((c_stdout_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE)) as *mut ::libc::FILE,
        c"hello world".as_ptr() as *const libc::c_char,
    );
    let mut in_: *mut ::libc::FILE =
        (*((c_stdin_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE));
    assert!((!((in_).is_null())));
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (c"printf".as_ptr()),
    );
    libc::printf(c"hello world".as_ptr() as *const libc::c_char);
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"a string".as_ptr()),
        (0..)
            .take_while(|&i| *(c"a string".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = std::mem::DropGuard::new(&raw mut s, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_mut_ptr()));
    {
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%s\n".as_ptr() as *const libc::c_char,
            ((*temporary!(
                __tmp_0,
                ({
                    temporary!(
                        __tmp_1 = std::slice::from_raw_parts(
                            (c"foo".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"foo".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    );
                    fn_0(&raw mut __tmp_0, ParameterObject::bind(&mut __tmp_1))
                })
            ))
            .as_ptr()),
        )
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*((fn2_1(LvalueRef::bind(&s))).as_ptr() as *const Vec<libc::c_char>)).as_ptr()),
    );
    log_to_2(
        (*((c_stdout_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE)),
        c"%s %d\n".as_ptr(),
        c"runtime".as_ptr(),
        4,
    );
    log_to_3(
        (*((c_stderr_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE)),
        c"%d\n".as_ptr(),
        5,
    );
    log_fmt_4(c"%d\n".as_ptr(), 6);
    libc::printf(
        c"{} %ju %jd\n".as_ptr() as *const libc::c_char,
        (5_u64),
        (-6_i32 as i64),
    );
    let mut fp: *mut ::libc::FILE =
        (*((c_stdout_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE));
    put_5(LvalueRef::bind(&mut (*fp)), c"value\n".as_ptr());
    let mut bytes: *const libc::c_char = c"\xe9\xc3\xa9".as_ptr();
    libc::printf(
        c"\xff%s|%c|%.1s|%5s\n".as_ptr() as *const libc::c_char,
        (bytes),
        ((*bytes.offset((0) as isize)) as i32),
        (bytes.offset((1) as isize)),
        (bytes),
    );
    libc::fprintf(
        (*((c_stderr_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE)) as *mut ::libc::FILE,
        c"\xff%s\n".as_ptr() as *const libc::c_char,
        (bytes),
    );
    libc::printf(c"no newline, ".as_ptr() as *const libc::c_char);
    put_5(LvalueRef::bind(&mut (*fp)), c"then fputs\n".as_ptr());
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
