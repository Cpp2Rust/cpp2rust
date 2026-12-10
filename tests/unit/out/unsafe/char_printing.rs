#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut made_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut made_0))
        });
        __static
    }
});
pub unsafe fn make_1(__return: *mut Vec<libc::c_char>, mut s: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)).prefix_inc();
    __return.write({
        let mut __tmp_0 = { s };
        std::slice::from_raw_parts(
            __tmp_0,
            (0..).take_while(|&i| *__tmp_0.add(i) != 0).count() + 1,
        )
        .to_vec()
    });
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(vec_, CxxVector<u8>, |vec_| {
        temporary!(__tmp_2: [ u8 ; 2] );
        temporary!(__tmp_1: CxxInitializerList<u8> );
        Constructor::constructor(
            (vec_),
            (({
                temporary!(
                    __tmp_1 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_2 = [195_u8, 167_u8,]);
                            &mut __tmp_2
                        } as *const u8),
                        2
                    )
                );
                &mut __tmp_1
            })
            .bind_parameter_object(),),
        )
    });
    let mut i: i32 = 27;
    let mut str: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"foo.".as_ptr(),
        (0..).take_while(|&i| *c"foo.".as_ptr().add(i) != 0).count() + 1,
    )
    .to_vec();
    write!((*libcc2rs::cout_unsafe()), "{:} a", i,);
    (*libcc2rs::cout_unsafe()).write_all(
        &([
            (&[(*CxxVector::element((&mut vec_).bind_lvalue(), 0_usize)) as u8] as &[u8]),
            (&[(*CxxVector::element((&mut vec_).bind_lvalue(), 1_usize)) as u8] as &[u8]),
            (&[('o' as libc::c_char) as u8] as &[u8]),
            (&(str)
                .split_last()
                .unwrap()
                .1
                .iter()
                .map(|&c| c as u8)
                .collect::<Vec<u8>>() as &[u8]),
            (b"\n" as &[u8]),
        ]
        .concat()),
    );
    write!((*libcc2rs::cout_unsafe()), "0x{:x}", 27,);
    (*libcc2rs::cout_unsafe()).write_all(
        &([
            (b" a\xc3\xa7ordas?" as &[u8]),
            (&[('\n' as libc::c_char) as u8] as &[u8]),
            (b"Sim, 0x" as &[u8]),
        ]
        .concat()),
    );
    write!((*libcc2rs::cout_unsafe()), "{:x}.\n", i,);
    write!((*libcc2rs::cout_unsafe()), "Hello, World!\n",);
    (*libcc2rs::cout_unsafe()).write_all(
        &([
            (&[(*CxxVector::element((&mut vec_).bind_lvalue(), 0_usize)) as u8] as &[u8]),
            (&[('\n' as libc::c_char) as u8] as &[u8]),
            (&[(*CxxVector::element((&mut vec_).bind_lvalue(), 1_usize)) as u8] as &[u8]),
            (&[('\n' as libc::c_char) as u8] as &[u8]),
        ]
        .concat()),
    );
    {
        temporary!(__tmp_3: Vec<libc::c_char>  = ZeroInitialization::zero_init());
        (*libcc2rs::cout_unsafe()).write_all(
            &([
                (&(*{
                    temporary!(__tmp_3, make_1(&raw mut __tmp_3, c"once".as_ptr(),));
                    &mut __tmp_3
                })
                .split_last()
                .unwrap()
                .1
                .iter()
                .map(|&c| c as u8)
                .collect::<Vec<u8>>() as &[u8]),
                (&[('\n' as libc::c_char) as u8] as &[u8]),
            ]
            .concat()),
        );
    };
    {
        temporary!(__tmp_4: Vec<libc::c_char>  = ZeroInitialization::zero_init());
        (*libcc2rs::cout_unsafe()).write_all(
            &(*{
                temporary!(__tmp_4, make_1(&raw mut __tmp_4, c"alone".as_ptr(),));
                &mut __tmp_4
            })
            .split_last()
            .unwrap()
            .1
            .iter()
            .map(|&c| c as u8)
            .collect::<Vec<u8>>(),
        );
    };
    write!((*libcc2rs::cout_unsafe()), "\n",);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (2)));
    let mut bytes: *const libc::c_char = c"\xe9\xc3\xa9".as_ptr();
    let mut ubytes: *const u8 = (bytes as *const u8);
    (*libcc2rs::cout_unsafe()).write_all(
        &([
            (::std::ffi::CStr::from_ptr(bytes as *const libc::c_char).to_bytes() as &[u8]),
            (&[('|' as libc::c_char) as u8] as &[u8]),
            (::std::ffi::CStr::from_ptr(ubytes as *const libc::c_char).to_bytes() as &[u8]),
            (&[('|' as libc::c_char) as u8] as &[u8]),
            (b"\xff" as &[u8]),
            (b"\n" as &[u8]),
        ]
        .concat()),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const made_0);
}
