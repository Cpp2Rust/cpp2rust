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
        let mut __tmp_1: [bool; 1];
        let mut __tmp_0: CxxInitializerList<bool>;
        Constructor::constructor(
            (v1),
            (({
                __tmp_0 = CxxInitializerList::new(
                    ({
                        __tmp_1 = [true];
                        &mut __tmp_1
                    } as *const bool),
                    1,
                );
                &mut __tmp_0
            })
            .bind_parameter_object(),),
        )
    });
    let mut r1: *mut bool = CxxVector::element((&mut v1).bind_lvalue(), 0_usize);
    {
        let mut __tmp_2: *mut bool;
        assert!(
            (*(*{
                __tmp_2 = CxxVector::element((&mut v1).bind_lvalue(), 0_usize);
                &mut __tmp_2
            })) && (*r1)
        )
    };
    {
        *r1 = false;
        r1
    };
    {
        let mut __tmp_3: *mut bool;
        assert!(
            !(*(*{
                __tmp_3 = CxxVector::element((&mut v1).bind_lvalue(), 0_usize);
                &mut __tmp_3
            }))
        )
    };
    let mut it: RandomAccessIterator<bool> = CxxVector::begin((&mut v1).bind_lvalue());
    let mut r2: *mut bool = Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr();
    {
        *r2 = true;
        r2
    };
    {
        let mut __tmp_4: *mut bool;
        assert!(
            *(*{
                __tmp_4 = CxxVector::element((&mut v1).bind_lvalue(), 0_usize);
                &mut __tmp_4
            })
        )
    };
    {
        let mut __tmp_6: *mut bool;
        match (({
            __tmp_6 = CxxVector::element((&mut v1).bind_lvalue(), 0_usize);
            &mut __tmp_6
        } as *mut *mut bool),)
        {
            (__tmp_5,) => {
                *(*__tmp_5) = false;
                (*__tmp_5)
            }
        }
    };
    {
        let mut __tmp_7: *mut bool;
        assert!(
            !(*(*{
                __tmp_7 = CxxVector::element((&mut v1).bind_lvalue(), 0_usize);
                &mut __tmp_7
            }))
        )
    };
    {
        object!(v, CxxVector<bool>, |v| {
            let mut __tmp_9: [bool; 3];
            let mut __tmp_8: CxxInitializerList<bool>;
            Constructor::constructor(
                (v),
                (({
                    __tmp_8 = CxxInitializerList::new(
                        ({
                            __tmp_9 = [false, false, false];
                            &mut __tmp_9
                        } as *const bool),
                        3,
                    );
                    &mut __tmp_8
                })
                .bind_parameter_object(),),
            )
        });
        let mut i: i32 = 0;
        let mut b: bool = {
            let mut __tmp_11: *mut bool;
            *match (({
                __tmp_11 = CxxVector::element((&mut v).bind_lvalue(), (i.postfix_inc() as usize));
                &mut __tmp_11
            } as *mut *mut bool),)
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
