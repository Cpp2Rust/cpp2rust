#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(str, (Vec<libc::c_char>), |str| (str).write(
        std::slice::from_raw_parts(
            (c"Hello, world!\n".as_ptr()),
            (0..)
                .take_while(|&i| *(c"Hello, world!\n".as_ptr()).add(i) != 0)
                .count()
                + 1
        )
        .to_vec(),
    ));
    let file: [libc::c_char; 27] = std::mem::transmute(*b"test_stdcopy_ostream\xc3\xa9.txt\0");
    {
        object!(ofs, (::std::fs::File), |ofs| {
            use ::std::os::unix::ffi::OsStrExt;
            (ofs).write(
                ::std::fs::File::create(::std::ffi::OsStr::from_bytes(
                    ::std::ffi::CStr::from_ptr((file.as_ptr())).to_bytes(),
                ))
                .unwrap(),
            )
        });
        {
            temporary!(__tmp_1: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_3: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __v: *mut ::std::fs::File = ZeroInitialization::zero_init();
                match (
                    (temporary!(
                        __tmp_1,
                        (&raw mut __tmp_1).write(RandomAccessIterator::Vec((str).as_mut_ptr()))
                    ) as *mut RandomAccessIterator<libc::c_char>),
                    (temporary!(
                        __tmp_3,
                        (&raw mut __tmp_3).write(RandomAccessIterator::Vec(
                            (str).as_mut_ptr().add((str).len() - 1)
                        ))
                    ) as *mut RandomAccessIterator<libc::c_char>),
                    {
                        {
                            let mut __v: *mut ::std::fs::File = ZeroInitialization::zero_init();
                            (&raw mut __v).write((&mut ofs).bind_lvalue().as_ptr());
                            __v
                        }
                    },
                ) {
                    (__tmp_0, __tmp_2, mut __tmp_4) => {
                        let __it = (__tmp_0).bind_parameter_object().as_ptr();
                        let __last = (__tmp_2).bind_parameter_object().as_ptr();
                        let __out = &mut *(__tmp_4);
                        let mut __bytes: Vec<u8> = Vec::new();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            let mut __c: libc::c_char = 0;
                            let mut __r = Indirection::indirection(__it.bind_lvalue_const());
                            ConvertibleTo::convert(&raw mut __c, (&raw mut __r).bind_rvalue());
                            __bytes.push(__c as u8);
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        __out.write_all(&__bytes);
                        (&raw mut __v).write((__tmp_4))
                    }
                };
            }
        };
        write!(ofs, "{:}", 42,);
    }
    let mut f: *mut ::libc::FILE = libc::fopen((file.as_ptr()), (c"rb".as_ptr()));
    let mut buf: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    let mut n: usize = c_fread(
        (buf.as_mut_ptr() as *mut ::libc::c_void),
        (1_usize),
        (::std::mem::size_of::<[libc::c_char; 32]>()),
        (f),
    );
    libc::fclose((f));
    assert!(((n) == (16_usize)));
    assert!(
        (((buf[(14) as usize] as i32) == (('4' as libc::c_char) as i32))
            && ((buf[(15) as usize] as i32) == (('2' as libc::c_char) as i32)))
    );
    libc::unlink((file.as_ptr()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
