extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_stat_0() {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_stat_test.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    match (Ptr::<i8>::from_string_literal(b"hello"))
        .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    assert!(
        ({
            let mut __tmp_0 = { (st.as_pointer()) };
            match (path).with_c_bytes(nix::sys::stat::stat) {
                Ok(__s) => {
                    (__tmp_0).with_mut(|__st| *__st = Stat::from_libc(&__s));
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 0)
    );
    assert!(({ (*st.borrow()).st_size } == (5 as ::libc::off_t)));
    assert!(
        (((field_ptr!((st.as_pointer()), st_mtime).bind_lvalue())
            .as_pointer()
            .read())
            > (0 as ::libc::time_t))
    );
    match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
}
pub fn test_fstat_1() {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_fstat_test.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    match (Ptr::<i8>::from_string_literal(b"hello world"))
        .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    0;
    let mut fd: i32 = (fp).with(|__f| __f.fd);
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    assert!(
        ({
            let mut __tmp_1 = { (st.as_pointer()) };
            match FdRegistry::with_fd((fd), |__fd| nix::sys::stat::fstat(__fd)) {
                Ok(__s) => {
                    (__tmp_1).with_mut(|__st| *__st = Stat::from_libc(&__s));
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 0)
    );
    assert!(({ (*st.borrow()).st_size } == (11 as ::libc::off_t)));
    assert!(
        (((field_ptr!((st.as_pointer()), st_mtime).bind_lvalue())
            .as_pointer()
            .read())
            > (0 as ::libc::time_t))
    );
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
}
pub fn test_st_mtime_access_2() {
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    let mut sp: Ptr<libcc2rs::Stat> = (st.as_pointer());
    (field_ptr!((st.as_pointer()), st_mtime).bind_lvalue())
        .as_pointer()
        .write((5 as ::libc::time_t));
    assert!(
        (((field_ptr!((st.as_pointer()), st_mtime).bind_lvalue())
            .as_pointer()
            .read())
            == (5 as ::libc::time_t))
    );
    (field_ptr!((sp), st_mtime).bind_lvalue())
        .as_pointer()
        .write((6 as ::libc::time_t));
    assert!(
        (((field_ptr!((sp), st_mtime).bind_lvalue())
            .as_pointer()
            .read())
            == (6 as ::libc::time_t))
    );
    {
        (field_ptr!((st.as_pointer()), st_mtime).bind_lvalue())
            .as_pointer()
            .with_mut(|__v| *__v = *__v + (2 as ::libc::time_t))
    };
    assert!(
        (((field_ptr!((st.as_pointer()), st_mtime).bind_lvalue())
            .as_pointer()
            .read())
            == (8 as ::libc::time_t))
    );
    {
        (field_ptr!((sp), st_mtime).bind_lvalue())
            .as_pointer()
            .with_mut(|__v| *__v = *__v - (1 as ::libc::time_t))
    };
    assert!(
        (((field_ptr!((sp), st_mtime).bind_lvalue())
            .as_pointer()
            .read())
            == (7 as ::libc::time_t))
    );
    (field_ptr!((st.as_pointer()), st_mtime).bind_lvalue())
        .as_pointer()
        .with_mut(|__v| __v.postfix_inc());
    (field_ptr!((sp), st_mtime).bind_lvalue())
        .as_pointer()
        .with_mut(|__v| {
            __v.prefix_inc();
        });
    assert!(
        (((field_ptr!((st.as_pointer()), st_mtime).bind_lvalue())
            .as_pointer()
            .read())
            == (9 as ::libc::time_t))
    );
    let mut mtime: Ptr<::libc::time_t> =
        ((field_ptr!((st.as_pointer()), st_mtime).bind_lvalue()).as_pointer());
    mtime.write((10 as ::libc::time_t));
    assert!(
        (((field_ptr!((st.as_pointer()), st_mtime).bind_lvalue())
            .as_pointer()
            .read())
            == (10 as ::libc::time_t))
    );
    let mut mtime_via_ptr: Ptr<::libc::time_t> =
        ((field_ptr!((sp), st_mtime).bind_lvalue()).as_pointer());
    mtime_via_ptr.write((11 as ::libc::time_t));
    assert!(((mtime.read()) == (11 as ::libc::time_t)));
    let mut copy: ::libc::time_t = ((field_ptr!((sp), st_mtime).bind_lvalue())
        .as_pointer()
        .read());
    assert!((copy == (11 as ::libc::time_t)));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_stat_0() });
    ({ test_fstat_1() });
    ({ test_st_mtime_access_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
