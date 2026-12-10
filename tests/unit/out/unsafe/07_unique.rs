#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fn_0(__return: *mut Option<Box<i32>>, u: ParameterObject<Option<Box<i32>>>) {
    let u = (u.as_ptr() as *mut Option<Box<i32>>);
    (*(*u)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)) = 10;
    __return.write((*u).take());
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut f: Option<Box<i32>> = {
        temporary!(__tmp_0: i32 );
        Some(Box::new(
            (*{
                temporary!(__tmp_0 = 8);
                &mut __tmp_0
            }),
        ))
    };
    (*f.as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)) = 9;
    let mut f_ptr1: *mut i32 = f
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    (*f_ptr1) = 10;
    let mut f_ptr2: *mut i32 = (&mut (*f
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
        as *mut i32);
    (*f_ptr2) = 11;
    {
        temporary!(__tmp_2: i32 );
        temporary!(__tmp_1: Option<Box<i32>> );
        {
            f = (*{
                temporary!(
                    __tmp_1 = Some(Box::new(
                        (*{
                            temporary!(__tmp_2 = 9);
                            &mut __tmp_2
                        })
                    ))
                );
                &mut __tmp_1
            })
            .take();
        }
    };
    {
        temporary!(__tmp_4: Option<Box<i32>> );
        temporary!(__tmp_3: Option<Box<i32>>  = ZeroInitialization::zero_init());
        {
            f = (*({
                temporary!(
                    __tmp_3,
                    ({
                        temporary!(__tmp_4 = f.take());
                        fn_0(&raw mut __tmp_3, ParameterObject::bind(&mut __tmp_4))
                    })
                );
                &mut __tmp_3
            }))
            .take();
        }
    };
    assert!(
        ((*f.as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (10))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
