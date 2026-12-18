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
    object!(v1, (CxxVector<bool>), |v1| Constructor::constructor(
        (v1),
        (
            (&mut (CxxInitializerList::new((&mut ([true,]) as *const bool), 1)))
                .bind_parameter_object(),
        )
    ));
    object!(r1, (*mut bool), |r1| (r1)
        .write(CxxVector::element((&mut v1).bind_lvalue(), (0_usize))));
    {
        temporary!(__tmp_0: *mut bool = ZeroInitialization::zero_init());
        assert!(
            ((*(*temporary!(
                __tmp_0,
                (&raw mut __tmp_0).write(CxxVector::element((&mut v1).bind_lvalue(), (0_usize)))
            ))) && (*(r1)))
        )
    };
    {
        *(r1) = (false);
        (r1)
    };
    {
        temporary!(__tmp_1: *mut bool = ZeroInitialization::zero_init());
        assert!(
            (!(*(*temporary!(
                __tmp_1,
                (&raw mut __tmp_1).write(CxxVector::element((&mut v1).bind_lvalue(), (0_usize)))
            ))))
        )
    };
    object!(it, (RandomAccessIterator<bool>), |it| (it)
        .write(CxxVector::begin((&mut v1).bind_lvalue())));
    object!(r2, (*mut bool), |r2| (r2).write(
        Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()
    ));
    {
        *(r2) = (true);
        (r2)
    };
    {
        temporary!(__tmp_2: *mut bool = ZeroInitialization::zero_init());
        assert!(
            (*(*temporary!(
                __tmp_2,
                (&raw mut __tmp_2).write(CxxVector::element((&mut v1).bind_lvalue(), (0_usize)))
            )))
        )
    };
    {
        temporary!(__tmp_4: *mut bool = ZeroInitialization::zero_init());
        match ((temporary!(
            __tmp_4,
            (&raw mut __tmp_4).write(CxxVector::element((&mut v1).bind_lvalue(), (0_usize)))
        ) as *mut *mut bool),)
        {
            (__tmp_3,) => {
                *(*__tmp_3) = (false);
                (*__tmp_3)
            }
        }
    };
    {
        temporary!(__tmp_5: *mut bool = ZeroInitialization::zero_init());
        assert!(
            (!(*(*temporary!(
                __tmp_5,
                (&raw mut __tmp_5).write(CxxVector::element((&mut v1).bind_lvalue(), (0_usize)))
            ))))
        )
    };
    {
        object!(v, (CxxVector<bool>), |v| Constructor::constructor(
            (v),
            (
                (&mut (CxxInitializerList::new((&mut ([false, false, false,]) as *const bool), 3)))
                    .bind_parameter_object(),
            )
        ));
        let mut i: i32 = 0;
        let mut b: bool = {
            temporary!(__tmp_7: *mut bool = ZeroInitialization::zero_init());
            *(match ((temporary!(
                __tmp_7,
                (&raw mut __tmp_7).write(CxxVector::element(
                    (&mut v).bind_lvalue(),
                    (i.postfix_inc() as usize)
                ))
            ) as *mut *mut bool),)
            {
                (__tmp_6,) => {
                    *(*__tmp_6) = (true);
                    (*__tmp_6)
                }
            })
        };
        assert!(((b) && ((i) == (1))));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
