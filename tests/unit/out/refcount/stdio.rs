extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_fputc_0() {
    {
        let __c = ('H' as i32) as u8;
        match ((libcc2rs::C_STDOUT
            .with(|__f| __f.as_pointer())
            .bind_lvalue())
        .as_pointer()
        .read())
        .with_mut(|__f| __f.write(&[__c]))
        {
            1 => __c as i32,
            _ => -1,
        }
    };
    {
        let __c = ('i' as i32) as u8;
        match ((libcc2rs::C_STDOUT
            .with(|__f| __f.as_pointer())
            .bind_lvalue())
        .as_pointer()
        .read())
        .with_mut(|__f| __f.write(&[__c]))
        {
            1 => __c as i32,
            _ => -1,
        }
    };
    {
        let __c = ('\n' as i32) as u8;
        match ((libcc2rs::C_STDOUT
            .with(|__f| __f.as_pointer())
            .bind_lvalue())
        .as_pointer()
        .read())
        .with_mut(|__f| __f.write(&[__c]))
        {
            1 => __c as i32,
            _ => -1,
        }
    };
}
pub fn test_fputs_1() {
    match (Ptr::<i8>::from_string_literal(b"hello")).with_c_bytes(|__bytes| {
        ((libcc2rs::C_STDOUT
            .with(|__f| __f.as_pointer())
            .bind_lvalue())
        .as_pointer()
        .read())
        .with_mut(|__f| __f.write(__bytes))
            == __bytes.len()
    }) {
        true => 0,
        false => -1,
    };
    {
        let __c = ('\n' as i32) as u8;
        match ((libcc2rs::C_STDOUT
            .with(|__f| __f.as_pointer())
            .bind_lvalue())
        .as_pointer()
        .read())
        .with_mut(|__f| __f.write(&[__c]))
        {
            1 => __c as i32,
            _ => -1,
        }
    };
    let mut s: Ptr<i8> = Ptr::<i8>::from_string_literal(b"from variable");
    match (s).with_c_bytes(|__bytes| {
        ((libcc2rs::C_STDOUT
            .with(|__f| __f.as_pointer())
            .bind_lvalue())
        .as_pointer()
        .read())
        .with_mut(|__f| __f.write(__bytes))
            == __bytes.len()
    }) {
        true => 0,
        false => -1,
    };
    {
        let __c = ('\n' as i32) as u8;
        match ((libcc2rs::C_STDOUT
            .with(|__f| __f.as_pointer())
            .bind_lvalue())
        .as_pointer()
        .read())
        .with_mut(|__f| __f.write(&[__c]))
        {
            1 => __c as i32,
            _ => -1,
        }
    };
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        (('b' as i32) as i8),
        (('u' as i32) as i8),
        (('f' as i32) as i8),
        (('\0' as i32) as i8),
    ])));
    match (buf.decay()).with_c_bytes(|__bytes| {
        ((libcc2rs::C_STDOUT
            .with(|__f| __f.as_pointer())
            .bind_lvalue())
        .as_pointer()
        .read())
        .with_mut(|__f| __f.write(__bytes))
            == __bytes.len()
    }) {
        true => 0,
        false => -1,
    };
    {
        let __c = ('\n' as i32) as u8;
        match ((libcc2rs::C_STDOUT
            .with(|__f| __f.as_pointer())
            .bind_lvalue())
        .as_pointer()
        .read())
        .with_mut(|__f| __f.write(&[__c]))
        {
            1 => __c as i32,
            _ => -1,
        }
    };
}
pub fn test_puts_2() {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"puts hello")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    let mut s: Ptr<i8> = Ptr::<i8>::from_string_literal(b"puts variable");
    {
        let mut __bytes = (s).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
}
pub fn test_fileno_3() {
    assert!(
        (((libcc2rs::C_STDIN.with(|__f| __f.as_pointer()).bind_lvalue())
            .as_pointer()
            .read())
        .with(|__f| __f.fd)
            == 0)
    );
    assert!(
        (((libcc2rs::C_STDOUT
            .with(|__f| __f.as_pointer())
            .bind_lvalue())
        .as_pointer()
        .read())
        .with(|__f| __f.fd)
            == 1)
    );
    assert!(
        (((libcc2rs::C_STDERR
            .with(|__f| __f.as_pointer())
            .bind_lvalue())
        .as_pointer()
        .read())
        .with(|__f| __f.fd)
            == 2)
    );
    let mut file: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_fileno_test.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(file).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(((fp).with(|__f| __f.fd) > 2));
    {
        let __r = (fp).with(|__f| __f.close());
        (fp).delete();
        __r
    };
    assert!(
        (match (file).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_fputc_0() });
    ({ test_fputs_1() });
    ({ test_puts_2() });
    ({ test_fileno_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
