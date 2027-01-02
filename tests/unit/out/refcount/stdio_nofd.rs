extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_fputc_fputs_0() {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_stdio_nofd_puts.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        ({
            let __c = ('A' as i32) as u8;
            match (fp).with_mut(|__f| __f.write(&[__c])) {
                1 => __c as i32,
                _ => -1,
            }
        } == ('A' as i32))
    );
    assert!(
        (match (Ptr::<i8>::from_string_literal(b"BCD\n"))
            .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
        {
            true => 0,
            false => -1,
        } >= 0)
    );
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    fp = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 16])));
    assert!(
        (libcc2rs::c_fread(
            ((buf.decay()).to_any()),
            (1_usize),
            (16_usize),
            ((fp).clone())
        ) == 5_usize)
    );
    assert!(
        (((buf.decay()).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"ABCD\n")).to_any()),
            (5_usize)
        ) == 0)
    );
    (*buf.borrow_mut())[(0) as usize] = 2_i8;
    assert!(
        (match (fp).with_mut(|__f| __f.seek((0_i64), (::libc::SEEK_SET))) {
            -1 => -1,
            _ => 0,
        } == 0)
    );
    assert!(
        (libcc2rs::c_fread(
            ((buf.decay().offset((1) as isize)).to_any()),
            (1_usize),
            ({ ((*buf.borrow())[(0) as usize] as usize) }),
            ((fp).clone())
        ) == 2_usize)
    );
    assert!(
        (((buf.decay()).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"\x02AB")).to_any()),
            (3_usize)
        ) == 0)
    );
    assert!((fprintf!((fp).clone(), b"%d", 7) < 0));
    assert!(((fp).with(|__f| __f.err) as i32 != 0));
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    assert!(
        (match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn test_puts_1() {
    assert!(
        ({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello from puts")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
                true => 0,
                false => -1,
            }
        } >= 0)
    );
}
pub fn test_fgets_getc_2() {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_stdio_nofd_gets.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        (match (Ptr::<i8>::from_string_literal(b"line1\nline2\n"))
            .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
        {
            true => 0,
            false => -1,
        } >= 0)
    );
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    fp = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    assert!(
        (!(({
            let mut __tmp_0 = { buf.decay() };
            if (8) <= 0 {
                Ptr::null()
            } else {
                let __max = ((8) - 1) as usize;
                let mut __dst = (__tmp_0).clone();
                let mut __count: usize = 0;
                let __failed = (fp).with_mut(|__f| {
                    let __prev_err = __f.err;
                    __f.err = false;
                    while __count < __max {
                        let __c = __f.getc();
                        if __c < 0 {
                            break;
                        }
                        __dst.write(__c as i8);
                        __dst += 1;
                        __count += 1;
                        if __c as u8 == b'\n' {
                            break;
                        }
                    }
                    let __read_err = __f.err;
                    __f.err |= __prev_err;
                    __read_err
                });
                if __failed || (__max > 0 && __count == 0) {
                    Ptr::null()
                } else {
                    __dst.write(0);
                    ((__tmp_0).clone())
                }
            }
        })
        .is_null()))
    );
    assert!(
        (((buf.decay()).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"line1\n")).to_any()),
            (7_usize)
        ) == 0)
    );
    assert!(((fp).with_mut(|__f| __f.getc()) == ('l' as i32)));
    assert!(
        (!(({
            let mut __tmp_1 = { buf.decay() };
            if (4) <= 0 {
                Ptr::null()
            } else {
                let __max = ((4) - 1) as usize;
                let mut __dst = (__tmp_1).clone();
                let mut __count: usize = 0;
                let __failed = (fp).with_mut(|__f| {
                    let __prev_err = __f.err;
                    __f.err = false;
                    while __count < __max {
                        let __c = __f.getc();
                        if __c < 0 {
                            break;
                        }
                        __dst.write(__c as i8);
                        __dst += 1;
                        __count += 1;
                        if __c as u8 == b'\n' {
                            break;
                        }
                    }
                    let __read_err = __f.err;
                    __f.err |= __prev_err;
                    __read_err
                });
                if __failed || (__max > 0 && __count == 0) {
                    Ptr::null()
                } else {
                    __dst.write(0);
                    ((__tmp_1).clone())
                }
            }
        })
        .is_null()))
    );
    assert!(
        (((buf.decay()).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"ine")).to_any()),
            (4_usize)
        ) == 0)
    );
    assert!(
        (!(({
            let mut __tmp_2 = { buf.decay() };
            if (8) <= 0 {
                Ptr::null()
            } else {
                let __max = ((8) - 1) as usize;
                let mut __dst = (__tmp_2).clone();
                let mut __count: usize = 0;
                let __failed = (fp).with_mut(|__f| {
                    let __prev_err = __f.err;
                    __f.err = false;
                    while __count < __max {
                        let __c = __f.getc();
                        if __c < 0 {
                            break;
                        }
                        __dst.write(__c as i8);
                        __dst += 1;
                        __count += 1;
                        if __c as u8 == b'\n' {
                            break;
                        }
                    }
                    let __read_err = __f.err;
                    __f.err |= __prev_err;
                    __read_err
                });
                if __failed || (__max > 0 && __count == 0) {
                    Ptr::null()
                } else {
                    __dst.write(0);
                    ((__tmp_2).clone())
                }
            }
        })
        .is_null()))
    );
    assert!(
        (((buf.decay()).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"2\n")).to_any()),
            (3_usize)
        ) == 0)
    );
    assert!(
        (({
            let mut __tmp_3 = { buf.decay() };
            if (8) <= 0 {
                Ptr::null()
            } else {
                let __max = ((8) - 1) as usize;
                let mut __dst = (__tmp_3).clone();
                let mut __count: usize = 0;
                let __failed = (fp).with_mut(|__f| {
                    let __prev_err = __f.err;
                    __f.err = false;
                    while __count < __max {
                        let __c = __f.getc();
                        if __c < 0 {
                            break;
                        }
                        __dst.write(__c as i8);
                        __dst += 1;
                        __count += 1;
                        if __c as u8 == b'\n' {
                            break;
                        }
                    }
                    let __read_err = __f.err;
                    __f.err |= __prev_err;
                    __read_err
                });
                if __failed || (__max > 0 && __count == 0) {
                    Ptr::null()
                } else {
                    __dst.write(0);
                    ((__tmp_3).clone())
                }
            }
        })
        .is_null())
    );
    let mut writer: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"ab")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((writer).is_null())));
    assert!(
        ({
            let __c = (255) as u8;
            match (writer).with_mut(|__f| __f.write(&[__c])) {
                1 => __c as i32,
                _ => -1,
            }
        } == 255)
    );
    assert!(
        ({
            let __r = (writer).with(|__f| __f.close());
            (writer).delete();
            __r
        } == 0)
    );
    assert!(((fp).with_mut(|__f| __f.getc()) == (-1_i32)));
    (*buf.borrow_mut())[(0) as usize] = (('x' as i32) as i8);
    assert!(
        (libcc2rs::c_fread(
            ((buf.decay()).to_any()),
            (1_usize),
            (1_usize),
            ((fp).clone())
        ) == 0_usize)
    );
    assert!(({ (((*buf.borrow())[(0) as usize] as i32) == ('x' as i32)) }));
    assert!((((fp).with(|__f| __f.eof) as i32 != 0) && (!((fp).with(|__f| __f.err) as i32 != 0))));
    assert!(((fp).with(|__f| __f.tell()) == 12_i64));
    assert!(
        (match (fp).with_mut(|__f| __f.seek((0_i64), (::libc::SEEK_CUR))) {
            -1 => -1,
            _ => 0,
        } == 0)
    );
    assert!((!((fp).with(|__f| __f.eof) as i32 != 0)));
    assert!(((fp).with_mut(|__f| __f.getc()) == 255));
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    assert!(
        (match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn test_fgets_size_one_and_error_flag_3() {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_stdio_nofd_gets_flag.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        (match (Ptr::<i8>::from_string_literal(b"line1\n"))
            .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
        {
            true => 0,
            false => -1,
        } >= 0)
    );
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    fp = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    (*buf.borrow_mut())[(0) as usize] = (('x' as i32) as i8);
    assert!(
        ({
            {
                let mut __tmp_4 = { buf.decay() };
                if (1) <= 0 {
                    Ptr::null()
                } else {
                    let __max = ((1) - 1) as usize;
                    let mut __dst = (__tmp_4).clone();
                    let mut __count: usize = 0;
                    let __failed = (fp).with_mut(|__f| {
                        let __prev_err = __f.err;
                        __f.err = false;
                        while __count < __max {
                            let __c = __f.getc();
                            if __c < 0 {
                                break;
                            }
                            __dst.write(__c as i8);
                            __dst += 1;
                            __count += 1;
                            if __c as u8 == b'\n' {
                                break;
                            }
                        }
                        let __read_err = __f.err;
                        __f.err |= __prev_err;
                        __read_err
                    });
                    if __failed || (__max > 0 && __count == 0) {
                        Ptr::null()
                    } else {
                        __dst.write(0);
                        ((__tmp_4).clone())
                    }
                }
            }
        } == { buf.decay() })
    );
    assert!(({ (((*buf.borrow())[(0) as usize] as i32) == ('\0' as i32)) }));
    assert!(
        (match (Ptr::<i8>::from_string_literal(b"x"))
            .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
        {
            true => 0,
            false => -1,
        } == (-1_i32))
    );
    assert!(((fp).with(|__f| __f.err) as i32 != 0));
    assert!(
        ({
            {
                let mut __tmp_5 = { buf.decay() };
                if (8) <= 0 {
                    Ptr::null()
                } else {
                    let __max = ((8) - 1) as usize;
                    let mut __dst = (__tmp_5).clone();
                    let mut __count: usize = 0;
                    let __failed = (fp).with_mut(|__f| {
                        let __prev_err = __f.err;
                        __f.err = false;
                        while __count < __max {
                            let __c = __f.getc();
                            if __c < 0 {
                                break;
                            }
                            __dst.write(__c as i8);
                            __dst += 1;
                            __count += 1;
                            if __c as u8 == b'\n' {
                                break;
                            }
                        }
                        let __read_err = __f.err;
                        __f.err |= __prev_err;
                        __read_err
                    });
                    if __failed || (__max > 0 && __count == 0) {
                        Ptr::null()
                    } else {
                        __dst.write(0);
                        ((__tmp_5).clone())
                    }
                }
            }
        } == { buf.decay() })
    );
    assert!(
        (((buf.decay()).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"line1\n")).to_any()),
            (7_usize)
        ) == 0)
    );
    assert!(((fp).with(|__f| __f.err) as i32 != 0));
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    assert!(
        (match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn test_freopen_4() {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_stdio_nofd_reopen.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        (match (Ptr::<i8>::from_string_literal(b"hello"))
            .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
        {
            true => 0,
            false => -1,
        } >= 0)
    );
    let mut fp2: Ptr<CFile> = {
        let __old = (fp).with(|__f| __f.fd);
        match __old {
            0..=2 => {}
            __fd => {
                FdRegistry::close(__fd);
            }
        }
        match CFile::open(
            &(path).to_c_u8_bytes(),
            &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
        ) {
            Some(__f) => {
                (fp).write(__f);
                ((fp).clone())
            }
            None => Ptr::null(),
        }
    };
    assert!((!((fp2).is_null())));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    assert!(
        (libcc2rs::c_fread(
            ((buf.decay()).to_any()),
            (1_usize),
            (8_usize),
            ((fp2).clone())
        ) == 5_usize)
    );
    assert!(
        (((buf.decay()).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"hello")).to_any()),
            (5_usize)
        ) == 0)
    );
    assert!(
        ({
            let __r = (fp2).with(|__f| __f.close());
            (fp2).delete();
            __r
        } == 0)
    );
    assert!(
        (match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn test_fseeko_5() {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_stdio_nofd_seek.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        (match (Ptr::<i8>::from_string_literal(b"hello world"))
            .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
        {
            true => 0,
            false => -1,
        } >= 0)
    );
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    fp = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        (match (fp).with_mut(|__f| __f.seek((6 as ::libc::off_t), (::libc::SEEK_SET))) {
            -1 => -1,
            _ => 0,
        } == 0)
    );
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    assert!(
        (libcc2rs::c_fread(
            ((buf.decay()).to_any()),
            (1_usize),
            (5_usize),
            ((fp).clone())
        ) == 5_usize)
    );
    assert!(
        (((buf.decay()).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"world")).to_any()),
            (5_usize)
        ) == 0)
    );
    assert!(
        (match (fp).with_mut(|__f| __f.seek((-5_i32 as ::libc::off_t), (::libc::SEEK_END))) {
            -1 => -1,
            _ => 0,
        } == 0)
    );
    assert!(((fp).with_mut(|__f| __f.getc()) == ('w' as i32)));
    assert!(
        (match (fp).with_mut(|__f| __f.seek((1 as ::libc::off_t), (::libc::SEEK_CUR))) {
            -1 => -1,
            _ => 0,
        } == 0)
    );
    assert!(((fp).with_mut(|__f| __f.getc()) == ('r' as i32)));
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    assert!(
        (match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn test_rename_6() {
    let mut from: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_stdio_nofd_from.tmp");
    let mut to: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_stdio_nofd_to.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(from).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        (match (Ptr::<i8>::from_string_literal(b"data"))
            .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
        {
            true => 0,
            false => -1,
        } >= 0)
    );
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    assert!(
        (match (from)
            .with_c_os_str(|__from| (to).with_c_os_str(|__to| ::std::fs::rename(__from, __to)))
        {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                -1
            }
        } == 0)
    );
    assert!(
        ((match CFile::open(
            &(from).to_c_u8_bytes(),
            &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes()
        ) {
            Some(__f) => Ptr::alloc(__f),
            None => Ptr::null(),
        })
        .is_null())
    );
    fp = match CFile::open(
        &(to).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    assert!(
        (match (from)
            .with_c_os_str(|__from| (to).with_c_os_str(|__to| ::std::fs::rename(__from, __to)))
        {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                -1
            }
        } == -1_i32)
    );
    assert!(
        (match (to).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn test_setvbuf_7() {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_stdio_nofd_vbuf.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!((0 == 0));
    assert!(
        (match (Ptr::<i8>::from_string_literal(b"x"))
            .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
        {
            true => 0,
            false => -1,
        } >= 0)
    );
    assert!((fprintf!((fp).clone(), b"%d", 42) == 2));
    assert!(
        ({
            let __r = (fp).with(|__f| __f.close());
            (fp).delete();
            __r
        } == 0)
    );
    assert!(
        (match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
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
    ({ test_fputc_fputs_0() });
    ({ test_puts_1() });
    ({ test_fgets_getc_2() });
    ({ test_fgets_size_one_and_error_flag_3() });
    ({ test_freopen_4() });
    ({ test_fseeko_5() });
    ({ test_rename_6() });
    ({ test_setvbuf_7() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
