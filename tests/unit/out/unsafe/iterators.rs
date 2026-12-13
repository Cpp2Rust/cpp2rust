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
    let mut x: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"hello".as_ptr(),
        (0..)
            .take_while(|&i| *c"hello".as_ptr().add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_x = std::mem::DropGuard::new(&raw mut x, |__p| unsafe { Destructible::destroy(__p) });
    {
        object!(__begin1, (RandomAccessIterator<libc::c_char>), |__begin1| {
            (__begin1).write(RandomAccessIterator::Vec(x.as_mut_ptr()))
        });
        object!(__end1, (RandomAccessIterator<libc::c_char>), |__end1| {
            (__end1).write(RandomAccessIterator::Vec(x.as_mut_ptr().add(x.len() - 1)))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let c : *mut libc::c_char = & mut ( * (({let mut __r: <RandomAccessIterator<libc::c_char>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (& mut __begin1 ).bind_lvalue_const()); __r}).as_ptr() as *mut libc::c_char ) ) ;
            (*c).prefix_inc();
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<libc::c_char>), |__begin1| {
            (__begin1).write(RandomAccessIterator::Vec(x.as_mut_ptr()))
        });
        object!(__end1, (RandomAccessIterator<libc::c_char>), |__end1| {
            (__end1).write(RandomAccessIterator::Vec(x.as_mut_ptr().add(x.len() - 1)))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let c : *mut libc::c_char = & mut ( * (({let mut __r: <RandomAccessIterator<libc::c_char>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (& mut __begin1 ).bind_lvalue_const()); __r}).as_ptr() as *mut libc::c_char ) ) ;
            libc::printf(c"%c\n".as_ptr() as *const libc::c_char, ((*c) as i32));
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<libc::c_char>), |__begin1| {
            (__begin1).write(RandomAccessIterator::Vec(x.as_mut_ptr()))
        });
        object!(__end1, (RandomAccessIterator<libc::c_char>), |__end1| {
            (__end1).write(RandomAccessIterator::Vec(x.as_mut_ptr().add(x.len() - 1)))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut c : libc::c_char = ( * (({let mut __r: <RandomAccessIterator<libc::c_char>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (& mut __begin1 ).bind_lvalue_const()); __r}).as_ptr() as *mut libc::c_char ) ) ;
            libc::printf(c"%c\n".as_ptr() as *const libc::c_char, (c as i32));
        }
    }
    object!(v, (CxxVector<*mut i32>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (&mut (Box::leak(Box::new(2)) as *mut i32)).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (&mut (Box::leak(Box::new(3)) as *mut i32)).bind_rvalue(),
    );
    {
        object!(__begin1, (RandomAccessIterator<*mut i32>), |__begin1| {
            (__begin1).write(CxxVector::begin((&mut v).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<*mut i32>), |__end1| (__end1)
            .write(CxxVector::end((&mut v).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut p: *mut i32 = (*(({
                let mut __r: <RandomAccessIterator<*mut i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (&mut __begin1).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut *mut i32));
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*p));
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
