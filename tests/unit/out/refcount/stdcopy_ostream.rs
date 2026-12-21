extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(str, (Vec<i8>), |str| {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"Hello, world!\n")).to_c_bytes();
        __bytes.push(0);
        (str.clone()).write(__bytes)
    });
    let file: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(
        b"test_stdcopy_ostream\xc3\xa9.txt\0",
    )));
    {
        object!(ofs, (::std::fs::File), |ofs| (ofs.clone()).write(
            (file.decay())
                .with_c_os_str(|__path| ::std::fs::File::create(__path))
                .expect("Failed to open file"),
        ));
        {
            temporary!(__tmp_1: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<Ptr<::std::fs::File>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                match (
                    temporary!(
                        __tmp_1,
                        (__tmp_1.as_pointer()).write(RandomAccessIterator::Vec((str.decay())))
                    ),
                    temporary!(
                        __tmp_3,
                        (__tmp_3.as_pointer())
                            .write(RandomAccessIterator::Vec((str.decay()).to_last()))
                    ),
                    {
                        {
                            let __v: Value<Ptr<::std::fs::File>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            (__v.as_pointer()).write((ofs.as_pointer()).bind_lvalue().as_pointer());
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    },
                ) {
                    (__tmp_0, __tmp_2, mut __tmp_4) => {
                        let __it = ((__tmp_0).clone()).bind_parameter_object();
                        let __last = ((__tmp_2).clone()).bind_parameter_object();
                        let mut __bytes: Vec<u8> = Vec::new();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            let __c: Value<i8> = Rc::new(RefCell::new(0));
                            let __r: Value<
                                <RandomAccessIterator<i8> as Indirection>::IndirectionResult,
                            > = Rc::new(RefCell::new(Indirection::indirection(
                                __it.as_pointer().bind_lvalue_const(),
                            )));
                            ConvertibleTo::convert(
                                __c.as_pointer(),
                                __r.as_pointer().bind_rvalue(),
                            );
                            __bytes.push(__c.as_pointer().read() as u8);
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        (__tmp_4).with(|__out| {
                            let mut __out: &::std::fs::File = __out;
                            __out.write_all(&__bytes)
                        });
                        (__v.as_pointer()).write(((__tmp_4).clone()))
                    }
                };
            }
        };
        write!(ofs.as_pointer(), "{:}", 42,);
    }
    let mut f: Ptr<CFile> = match CFile::open(
        &(file.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 32])));
    let mut n: usize = libcc2rs::c_fread(
        ((buf.decay()).to_any()),
        (1_usize),
        (::std::mem::size_of::<[i8; 32]>()),
        ((f).clone()),
    );
    {
        let __r = (f).with(|__f| __f.close());
        (f).delete();
        __r
    };
    assert!((n == 16_usize));
    assert!(
        ({
            (((*buf.borrow())[(14) as usize] as i32) == (('4' as i8) as i32))
                && (((*buf.borrow())[(15) as usize] as i32) == (('2' as i8) as i32))
        })
    );
    match (file.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
