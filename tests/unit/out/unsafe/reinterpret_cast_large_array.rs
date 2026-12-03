extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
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
    let N: i32 = 10000;
    let mut arr: *mut u32 = libcc2rs::alloc_array_unsafe::<u32>((N as usize), || 0_u32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                (*arr.offset((i) as isize)) = 0_u32;
            }
            i.postfix_inc();
        }
    }
    (*arr.offset(((N) - (1)) as isize)) = 3148519816_u32;
    let mut words: *mut u16 = (arr as *mut u16);
    assert!((((*words.offset((((N) * (2)) - (1)) as isize)) as i32) == (48042)));
    assert!((((*words.offset((((N) * (2)) - (2)) as isize)) as i32) == (39304)));
    {
        let __p = arr;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
