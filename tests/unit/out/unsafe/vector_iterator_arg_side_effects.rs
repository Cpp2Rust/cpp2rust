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
    let mut v: Vec<i32> = Vec::from([1, 2, 3, 4]);
    let mut it: UnsafeRandomAccessIterator<i32> = v.begin();
    {
        it.iter_inc();
    };
    let mut r: UnsafeRandomAccessIterator<i32> = {
        let mut __tmp_0 = { <UnsafeRandomAccessIterator<i32>>::from(it.iter_post_inc()) };
        let pos = __tmp_0.iter_distance(&UnsafeRandomAccessIterator::Vec(v.as_mut_ptr())) as usize;
        v.remove(pos);
        (__tmp_0).clone()
    };
    assert!(((*r.iter_deref()) == (3)));
    assert!(((v.len()) == (3_usize)));
    let mut it2: UnsafeRandomAccessIterator<i32> = v.begin();
    {
        r = {
            let mut __tmp_1: i32 = 9;
            {
                let pos = <UnsafeRandomAccessIterator<i32>>::from(it2.iter_post_inc())
                    .iter_distance(&UnsafeRandomAccessIterator::Vec(v.as_mut_ptr()))
                    as usize;
                UnsafeRandomAccessIterator::Vec(
                    v.insert_mut(pos, move_constructed(&mut *&mut __tmp_1)),
                )
            }
        };
    };
    assert!((((*r.iter_deref()) == (9)) && ((v[(0_usize)]) == (9))) && ((v.len()) == (4_usize)));
    let c: *const Vec<i32> = &v;
    let mut i: i32 = 1;
    assert!((((&(*c))[(i.postfix_inc() as usize)]) == (1)) && ((i) == (2)));
    let mut w: Vec<i32> = Vec::from([10, 20, 30, 40]);
    let mut a: UnsafeRandomAccessIterator<i32> = w.end();
    let ra: *mut UnsafeRandomAccessIterator<i32> = &mut (*{
        a.iter_add_assign(-3_isize);
        &mut a
    });
    assert!(
        ((ra) == (&mut a as *mut UnsafeRandomAccessIterator<i32>)) && ((*a.iter_deref()) == (20))
    );
    let rb: *mut UnsafeRandomAccessIterator<i32> = &mut (*{
        a.iter_inc();
        &mut a
    });
    assert!(
        ((rb) == (&mut a as *mut UnsafeRandomAccessIterator<i32>)) && ((*a.iter_deref()) == (30))
    );
    let rc: *mut UnsafeRandomAccessIterator<i32> = &mut (*{
        a.iter_dec();
        &mut a
    });
    assert!(
        ((rc) == (&mut a as *mut UnsafeRandomAccessIterator<i32>)) && ((*a.iter_deref()) == (20))
    );
    let rd: *mut UnsafeRandomAccessIterator<i32> = &mut (*{
        a.iter_add_assign(2_isize);
        &mut a
    });
    assert!(
        ((rd) == (&mut a as *mut UnsafeRandomAccessIterator<i32>)) && ((*a.iter_deref()) == (40))
    );
    let mut b: UnsafeRandomAccessIterator<i32> = w.begin();
    let mut x: i32 = (*(*{
        b.iter_inc();
        &mut b
    })
    .iter_deref());
    assert!(((x) == (20)));
    let mut k: UnsafeRandomAccessIterator<i32> = (*{
        b.iter_inc();
        &mut b
    })
    .clone();
    {
        k.iter_inc();
    };
    assert!(((*k.iter_deref()) == (40)) && ((*b.iter_deref()) == (30)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
