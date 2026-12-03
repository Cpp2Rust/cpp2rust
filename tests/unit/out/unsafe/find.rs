extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct P {
    pub x: i32,
}
impl std::cmp::PartialEq for P {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            WeaklyEqualityComparableWithUnsafe::equal((self as *const Self), (other as *const Self))
        }
    }
}
impl std::cmp::Eq for P {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: Vec<i32> = Vec::new();
    {
        let mut __tmp_0: i32 = 1;
        v.push_moved(&mut __tmp_0)
    };
    {
        let mut __tmp_1: i32 = 2;
        v.push_moved(&mut __tmp_1)
    };
    {
        let mut __tmp_2: i32 = 3;
        v.push_moved(&mut __tmp_2)
    };
    let mut v_begin: UnsafeRandomAccessIterator<i32> = v.begin();
    let mut v_end: UnsafeRandomAccessIterator<i32> = v.end();
    let mut it: UnsafeRandomAccessIterator<i32> = {
        let mut __tmp_3 = { (v_end).clone() };
        let mut __it = (v_begin).clone();
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_3)
            && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &2)
        {
            __it.iter_inc();
        }
        __it
    };
    let mut v_result_true: bool = WeaklyEqualityComparableWithUnsafe::not_equal(&it, &v.end());
    let mut m: UnsafeMap<i32, (i32, f64)> = UnsafeMap::new();
    {
        let mut __tmp_4: i32;
        (*{
            __tmp_4 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_4, |__k| cpp_move_unsafe!(__k), || 0_f64))
        }) = 1_f64
    };
    {
        let mut __tmp_5: i32;
        (*{
            __tmp_5 = 2;
            &raw mut (*m.subscript_move(&mut __tmp_5, |__k| cpp_move_unsafe!(__k), || 0_f64))
        }) = 2_f64
    };
    {
        let mut __tmp_6: i32;
        (*{
            __tmp_6 = 3;
            &raw mut (*m.subscript_move(&mut __tmp_6, |__k| cpp_move_unsafe!(__k), || 0_f64))
        }) = 3_f64
    };
    let mut m_begin: UnsafeBidirectionalIterator<(i32, f64)> = m.begin();
    let mut m_end: UnsafeBidirectionalIterator<(i32, f64)> = m.end();
    let mut m_result_true: bool = WeaklyEqualityComparableWithUnsafe::not_equal(&m_begin, &m_end);
    assert!(
        ((v_result_true) && (m_result_true))
            && (WeaklyEqualityComparableWithUnsafe::equal(
                &{
                    let mut __tmp_7 = { v.begin() };
                    let mut __tmp_8 = { v.begin() };
                    let mut __it = (__tmp_7).clone();
                    while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_8)
                        && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &2)
                    {
                        __it.iter_inc();
                    }
                    __it
                },
                &v.begin()
            ))
    );
    let mut w: Vec<i32> = Vec::from([1, 2, 3, 4, 5]);
    assert!(WeaklyEqualityComparableWithUnsafe::equal(
        &{
            let mut __tmp_9 = { w.begin().iter_add(2_isize) };
            let mut __tmp_10 = { w.end() };
            let mut __it = (__tmp_9).clone();
            while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_10)
                && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &4)
            {
                __it.iter_inc();
            }
            __it
        },
        &w.begin().iter_add(3_isize)
    ));
    assert!(WeaklyEqualityComparableWithUnsafe::equal(
        &{
            let mut __tmp_11 = { w.begin().iter_add(2_isize) };
            let mut __tmp_12 = { w.end() };
            let mut __it = (__tmp_11).clone();
            while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_12)
                && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &1)
            {
                __it.iter_inc();
            }
            __it
        },
        &w.end()
    ));
    assert!(WeaklyEqualityComparableWithUnsafe::equal(
        &{
            let mut __tmp_13 = { w.begin().iter_add(2_isize) };
            let mut __tmp_14 = { w.begin().iter_add(4_isize) };
            let mut __it = (__tmp_13).clone();
            while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_14)
                && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &5)
            {
                __it.iter_inc();
            }
            __it
        },
        &w.begin().iter_add(4_isize)
    ));
    let mut p: Vec<P> = Vec::from([P { x: 0 }, P { x: 1 }, P { x: 2 }]);
    assert!(WeaklyEqualityComparableWithUnsafe::equal(
        &{
            let mut __tmp_15 = { p.begin() };
            let mut __tmp_16 = { p.end() };
            let mut __it = (__tmp_15).clone();
            while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_16)
                && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &(P { x: 1 }))
            {
                __it.iter_inc();
            }
            __it
        },
        &p.begin().iter_add(1_isize)
    ));
    return 0;
}
impl WeaklyEqualityComparableWithUnsafe for P {
    unsafe fn equal(this: *const Self, o: *const P) -> bool {
        return (((*this).x) == ((*o).x));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
