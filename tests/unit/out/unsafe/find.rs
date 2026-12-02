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
    MemberwiseUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[memberwise(default_constructor)]
pub struct P {
    pub x: i32,
}
impl P {
    pub unsafe fn operator_eq(&self, o: *const P) -> bool {
        return ((self.x) == ((*o).x));
    }
}
impl std::cmp::PartialEq for P {
    fn eq(&self, other: &Self) -> bool {
        unsafe { P::operator_eq(self, other as *const P) }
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
        let __a1 = move_constructed_unsafe(&raw mut 1);
        v.push(__a1)
    };
    {
        let __a1 = move_constructed_unsafe(&raw mut 2);
        v.push(__a1)
    };
    {
        let __a1 = move_constructed_unsafe(&raw mut 3);
        v.push(__a1)
    };
    let mut v_begin: UnsafeRandomAccessIterator<i32> = v.begin();
    let mut v_end: UnsafeRandomAccessIterator<i32> = v.end();
    let mut it: UnsafeRandomAccessIterator<i32> = {
        let mut __tmp_0 = { (v_end).clone() };
        let mut __it = (v_begin).clone();
        while __it != __tmp_0 && *__it.iter_deref() != 2 {
            __it.iter_inc();
        }
        __it
    };
    let mut v_result_true: bool = it != v.end();
    let mut m: UnsafeMap<i32, (i32, f64)> = UnsafeMap::new();
    {
        let mut __tmp_1: i32;
        (*{
            __tmp_1 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_1, |__k| cpp_move_unsafe!(__k), || 0_f64))
        }) = 1_f64
    };
    {
        let mut __tmp_2: i32;
        (*{
            __tmp_2 = 2;
            &raw mut (*m.subscript_move(&mut __tmp_2, |__k| cpp_move_unsafe!(__k), || 0_f64))
        }) = 2_f64
    };
    {
        let mut __tmp_3: i32;
        (*{
            __tmp_3 = 3;
            &raw mut (*m.subscript_move(&mut __tmp_3, |__k| cpp_move_unsafe!(__k), || 0_f64))
        }) = 3_f64
    };
    let mut m_begin: UnsafeBidirectionalIterator<(i32, f64)> = m.begin();
    let mut m_end: UnsafeBidirectionalIterator<(i32, f64)> = m.end();
    let mut m_result_true: bool = m_begin != m_end;
    assert!(
        ((v_result_true) && (m_result_true))
            && ({
                let mut __tmp_4 = { v.begin() };
                let mut __tmp_5 = { v.begin() };
                let mut __it = (__tmp_4).clone();
                while __it != __tmp_5 && *__it.iter_deref() != 2 {
                    __it.iter_inc();
                }
                __it
            } == v.begin())
    );
    let mut w: Vec<i32> = Vec::from([1, 2, 3, 4, 5]);
    assert!(
        {
            let mut __tmp_6 = { w.begin().iter_add(2_isize) };
            let mut __tmp_7 = { w.end() };
            let mut __it = (__tmp_6).clone();
            while __it != __tmp_7 && *__it.iter_deref() != 4 {
                __it.iter_inc();
            }
            __it
        } == w.begin().iter_add(3_isize)
    );
    assert!(
        {
            let mut __tmp_8 = { w.begin().iter_add(2_isize) };
            let mut __tmp_9 = { w.end() };
            let mut __it = (__tmp_8).clone();
            while __it != __tmp_9 && *__it.iter_deref() != 1 {
                __it.iter_inc();
            }
            __it
        } == w.end()
    );
    assert!(
        {
            let mut __tmp_10 = { w.begin().iter_add(2_isize) };
            let mut __tmp_11 = { w.begin().iter_add(4_isize) };
            let mut __it = (__tmp_10).clone();
            while __it != __tmp_11 && *__it.iter_deref() != 5 {
                __it.iter_inc();
            }
            __it
        } == w.begin().iter_add(4_isize)
    );
    let mut p: Vec<P> = Vec::from([P { x: 0 }, P { x: 1 }, P { x: 2 }]);
    assert!(
        {
            let mut __tmp_12 = { p.begin() };
            let mut __tmp_13 = { p.end() };
            let mut __it = (__tmp_12).clone();
            while __it != __tmp_13 && *__it.iter_deref() != (P { x: 1 }) {
                __it.iter_inc();
            }
            __it
        } == p.begin().iter_add(1_isize)
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
