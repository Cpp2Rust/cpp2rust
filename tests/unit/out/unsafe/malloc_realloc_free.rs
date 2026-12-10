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
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut p: *mut i32 = ((c_malloc(::std::mem::size_of::<i32>())) as *mut i32);
        (*{ p }) = 42;
        assert!((({ (*{ p }) }) == (42)));
        c_free(({ p } as *mut ::libc::c_void));
        let mut arr: *mut i32 =
            ((c_malloc((4_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))))
                as *mut i32);
        {
            let mut i: i32 = 0;
            'loop_: while (({ i }) < (4)) {
                'for_body: {
                    (*{ arr }.offset(({ i }) as isize)) = (({ i }) * (10));
                }
                i.postfix_inc();
            }
        }
        assert!((({ (*{ arr }.offset((0) as isize)) }) == (0)));
        assert!((({ (*{ arr }.offset((3) as isize)) }) == (30)));
        c_free(({ arr } as *mut ::libc::c_void));
        let mut grow: *mut i32 =
            ((c_malloc((2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))))
                as *mut i32);
        (*{ grow }.offset((0) as isize)) = 1;
        (*{ grow }.offset((1) as isize)) = 2;
        grow = ((c_realloc(
            ({ grow } as *mut ::libc::c_void),
            (4_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)),
        )) as *mut i32);
        (*{ grow }.offset((2) as isize)) = 3;
        (*{ grow }.offset((3) as isize)) = 4;
        assert!((({ (*{ grow }.offset((0) as isize)) }) == (1)));
        assert!((({ (*{ grow }.offset((1) as isize)) }) == (2)));
        assert!((({ (*{ grow }.offset((2) as isize)) }) == (3)));
        assert!((({ (*{ grow }.offset((3) as isize)) }) == (4)));
        c_free(({ grow } as *mut ::libc::c_void));
        let mut zeros: *mut i32 = ((c_calloc(4_usize, ::std::mem::size_of::<i32>())) as *mut i32);
        {
            let mut i: i32 = 0;
            'loop_: while (({ i }) < (4)) {
                'for_body: {
                    assert!((({ (*{ zeros }.offset(({ i }) as isize)) }) == (0)));
                }
                i.postfix_inc();
            }
        }
        c_free(({ zeros } as *mut ::libc::c_void));
    }
    let mut pmalloc: Option<unsafe fn(usize) -> *mut ::libc::c_void> = Some(c_malloc);
    let mut pfree: Option<unsafe fn(*mut ::libc::c_void)> = Some(c_free);
    let mut prealloc: Option<unsafe fn(*mut ::libc::c_void, usize) -> *mut ::libc::c_void> =
        Some(c_realloc);
    let mut pcalloc: Option<unsafe fn(usize, usize) -> *mut ::libc::c_void> = Some(c_calloc);
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut p: *mut i32 = (({ pmalloc }).unwrap()(::std::mem::size_of::<i32>()) as *mut i32);
        (*{ p }) = 42;
        assert!((({ (*{ p }) }) == (42)));
        ({ pfree }).unwrap()(({ p } as *mut ::libc::c_void));
        let mut arr: *mut i32 = (({ pmalloc }).unwrap()(
            (4_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)),
        ) as *mut i32);
        {
            let mut i: i32 = 0;
            'loop_: while (({ i }) < (4)) {
                'for_body: {
                    (*{ arr }.offset(({ i }) as isize)) = (({ i }) * (10));
                }
                i.postfix_inc();
            }
        }
        assert!((({ (*{ arr }.offset((0) as isize)) }) == (0)));
        assert!((({ (*{ arr }.offset((3) as isize)) }) == (30)));
        ({ pfree }).unwrap()(({ arr } as *mut ::libc::c_void));
        let mut grow: *mut i32 = (({ pmalloc }).unwrap()(
            (2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)),
        ) as *mut i32);
        (*{ grow }.offset((0) as isize)) = 1;
        (*{ grow }.offset((1) as isize)) = 2;
        grow = (({ prealloc }).unwrap()(
            ({ grow } as *mut ::libc::c_void),
            (4_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)),
        ) as *mut i32);
        (*{ grow }.offset((2) as isize)) = 3;
        (*{ grow }.offset((3) as isize)) = 4;
        assert!((({ (*{ grow }.offset((0) as isize)) }) == (1)));
        assert!((({ (*{ grow }.offset((1) as isize)) }) == (2)));
        assert!((({ (*{ grow }.offset((2) as isize)) }) == (3)));
        assert!((({ (*{ grow }.offset((3) as isize)) }) == (4)));
        ({ pfree }).unwrap()(({ grow } as *mut ::libc::c_void));
        let mut zeros: *mut i32 =
            (({ pcalloc }).unwrap()(4_usize, ::std::mem::size_of::<i32>()) as *mut i32);
        {
            let mut i: i32 = 0;
            'loop_: while (({ i }) < (4)) {
                'for_body: {
                    assert!((({ (*{ zeros }.offset(({ i }) as isize)) }) == (0)));
                }
                i.postfix_inc();
            }
        }
        ({ pfree }).unwrap()(({ zeros } as *mut ::libc::c_void));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
