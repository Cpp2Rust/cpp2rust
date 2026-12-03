extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fn_0(v: *mut Vec<i32>, mut v3: Vec<i32>) {
    {
        let mut __tmp_0: i32 = 20;
        (*v).push_moved(&mut __tmp_0)
    };
    let mut x: i32 = 0_i32;
    let mut v2: Vec<i32> = Vec::new();
    let mut v4: *mut Vec<i32> = (&mut v3 as *mut Vec<i32>);
    {
        let mut __tmp_1: i32 = 0;
        v2.push_moved(&mut __tmp_1)
    };
    {
        let mut __tmp_2: i32 = 1;
        v2.push_moved(&mut __tmp_2)
    };
    {
        let mut __tmp_3: i32 = 3;
        v2.push_moved(&mut __tmp_3)
    };
    x = (&mut (*v))[(2_usize)];
    v2[(0_usize)] = 1;
    (&mut (*if true {
        (&mut v3 as *mut Vec<i32>)
    } else {
        (v)
    }))[(0_usize)] = 7;
    {
        CopyAssignableUnsafe::copy_assign(&raw mut v2, LvalueRefUnsafe::bind(v));
    };
    (&mut (*v4))[(1_usize)] = 13;
    assert!(((x) == (6)));
    assert!((((&mut (*v))[0]) == (4)));
    assert!((((&mut (*v))[(1_usize)]) == (5)));
    assert!((((&mut (*v))[(2_usize)]) == (6)));
    assert!(
        ((*{
            let __n = (*v).len() - 1;
            &mut (&mut (*v))[__n]
        }) == (20))
    );
    assert!(((v2[(0_usize)]) == (4)));
    assert!(((v2[(1_usize)]) == (5)));
    assert!(((v2[(2_usize)]) == (6)));
    assert!(((v3[(0_usize)]) == (7)));
    assert!(((v3[(1_usize)]) == (13)));
    {
        let mut __tmp_4: i32 = 20;
        (*v).push_moved(&mut __tmp_4)
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut v2: Vec<i32> = Vec::new();
    {
        let mut __tmp_5: i32 = 4;
        v.push_moved(&mut __tmp_5)
    };
    {
        let mut __tmp_6: i32 = 5;
        v.push_moved(&mut __tmp_6)
    };
    {
        let mut __tmp_7: i32 = 6;
        v.push_moved(&mut __tmp_7)
    };
    {
        let mut __tmp_8: i32 = 8;
        v2.push_moved(&mut __tmp_8)
    };
    {
        let mut __tmp_9: i32 = 9;
        v2.push_moved(&mut __tmp_9)
    };
    (unsafe { fn_0(&mut v, copy_constructed_unsafe(&mut v2)) });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
