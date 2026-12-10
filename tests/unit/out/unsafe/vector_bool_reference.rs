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
    object!(v1, CxxVector<bool>, |v1| {
        temporary!(__tmp_1: [ bool ; 1]  = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxInitializerList<bool>  = ZeroInitialization::zero_init());
        Constructor::constructor(
            (v1),
            ((temporary!(
                __tmp_0 =
                    CxxInitializerList::new((temporary!(__tmp_1 = [true,]) as *const bool), 1)
            ))
            .bind_parameter_object(),),
        )
    });
    let mut r1: *mut bool = CxxVector::element((&mut v1).bind_lvalue(), 0_usize);
    {
        temporary!(__tmp_2: *mut bool  = ZeroInitialization::zero_init());
        assert!(
            (*(*temporary!(__tmp_2 = CxxVector::element((&mut v1).bind_lvalue(), 0_usize))))
                && (*r1)
        )
    };
    {
        *r1 = false;
        r1
    };
    {
        temporary!(__tmp_3: *mut bool  = ZeroInitialization::zero_init());
        assert!(!(*(*temporary!(__tmp_3 = CxxVector::element((&mut v1).bind_lvalue(), 0_usize)))))
    };
    let mut it: RandomAccessIterator<bool> = CxxVector::begin((&mut v1).bind_lvalue());
    let mut r2: *mut bool = Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr();
    {
        *r2 = true;
        r2
    };
    {
        temporary!(__tmp_4: *mut bool  = ZeroInitialization::zero_init());
        assert!(*(*temporary!(__tmp_4 = CxxVector::element((&mut v1).bind_lvalue(), 0_usize))))
    };
    {
        temporary!(__tmp_6: *mut bool  = ZeroInitialization::zero_init());
        match (
            (temporary!(__tmp_6 = CxxVector::element((&mut v1).bind_lvalue(), 0_usize))
                as *mut *mut bool),
        ) {
            (__tmp_5,) => {
                *(*__tmp_5) = false;
                (*__tmp_5)
            }
        }
    };
    {
        temporary!(__tmp_7: *mut bool  = ZeroInitialization::zero_init());
        assert!(!(*(*temporary!(__tmp_7 = CxxVector::element((&mut v1).bind_lvalue(), 0_usize)))))
    };
    {
        object!(v, CxxVector<bool>, |v| {
            temporary!(__tmp_9: [ bool ; 3]  = ZeroInitialization::zero_init());
            temporary!(__tmp_8: CxxInitializerList<bool>  = ZeroInitialization::zero_init());
            Constructor::constructor(
                (v),
                ((temporary!(
                    __tmp_8 = CxxInitializerList::new(
                        (temporary!(__tmp_9 = [false, false, false,]) as *const bool),
                        3
                    )
                ))
                .bind_parameter_object(),),
            )
        });
        let mut i: i32 = 0;
        let mut b: bool = {
            temporary!(__tmp_11: *mut bool  = ZeroInitialization::zero_init());
            *match ((temporary!(
                __tmp_11 = CxxVector::element((&mut v).bind_lvalue(), (i.postfix_inc() as usize))
            ) as *mut *mut bool),)
            {
                (__tmp_10,) => {
                    *(*__tmp_10) = true;
                    (*__tmp_10)
                }
            }
        };
        assert!((b) && ((i) == (1)));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
