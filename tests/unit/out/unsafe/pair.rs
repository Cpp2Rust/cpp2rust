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
    let mut p1: (f64, i32) = ((1 as f64), 2);
    assert!(((*((p1.0).as_ptr() as *mut f64)) == (1_f64)));
    assert!(((*((p1.1).as_ptr() as *mut i32)) == (2)));
    let mut p2: (f64, i32) = ((3 as f64), 4);
    assert!(((*((p2.0).as_ptr() as *mut f64)) == (3_f64)));
    assert!(((*((p2.1).as_ptr() as *mut i32)) == (4)));
    object!(p3, ((f64, i32)), |p3| {
        temporary!(__tmp_1: (i32, i32) = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_1 = (5, 6)) as *mut (i32, i32)),) {
            (__tmp_0,) => {
                {
                    let (__return, (__arg0,)) =
                        (&raw mut (*(p3)).0, ((&mut (*__tmp_0).0).bind_rvalue(),));
                    let __arg0 = (__arg0.as_ptr() as *mut i32);
                    __return.write(((*__arg0) as f64));
                };
                {
                    let (__return, (__arg0,)) =
                        (&raw mut (*(p3)).1, ((&mut (*__tmp_0).1).bind_rvalue(),));
                    let __arg0 = (__arg0.as_ptr() as *mut i32);
                    __return.write((*__arg0));
                };
            }
        }
    });
    assert!(((*((p3.0).as_ptr() as *mut f64)) == (5_f64)));
    assert!(((*((p3.1).as_ptr() as *mut i32)) == (6)));
    let arr: [i32; 2] = [1, 2];
    let mut n: u32 = 2_u32;
    object!(
        const_ptr_pairs,
        (CxxVector<(*const i32, u64)>),
        |const_ptr_pairs| Constructor::constructor((const_ptr_pairs), (1_usize,))
    );
    {
        temporary!(__tmp_4: (*const i32, u32) = ZeroInitialization::zero_init());
        match (
            (((&mut *CxxVector::element((&mut const_ptr_pairs).bind_lvalue(), 0_usize)).as_ptr()
                as *mut (*const i32, u64)) as *mut (*const i32, u64)),
            (temporary!(__tmp_4 = (arr.as_ptr().offset((1) as isize), n))
                as *mut (*const i32, u32)),
        ) {
            (__tmp_2, __tmp_3) => {
                {
                    let (__lhs, __arg0) =
                        (&raw mut (*__tmp_2).0, (&mut (*__tmp_3).0).bind_rvalue());
                    let __arg0 = (__arg0.as_ptr() as *mut *const i32);
                    (*__lhs) = (*__arg0);
                };
                {
                    let (__lhs, __arg0) =
                        (&raw mut (*__tmp_2).1, (&mut (*__tmp_3).1).bind_rvalue());
                    let __arg0 = (__arg0.as_ptr() as *mut u32);
                    (*__lhs) = ((*__arg0) as u64);
                };
                (*__tmp_2)
            }
        }
    };
    assert!(( ( ( ( * ( * ((( * ((&mut *CxxVector::element((& mut const_ptr_pairs ).bind_lvalue(), 0_usize ) ).as_ptr() as *mut (*const i32, u64) ) ) .0).as_ptr() as *mut *const i32 ) ) ) ) == ( 2 ) ) ) && ( ( ( ( * ((( * ((&mut *CxxVector::element((& mut const_ptr_pairs ).bind_lvalue(), 0_usize ) ).as_ptr() as *mut (*const i32, u64) ) ) .1).as_ptr() as *mut u64 ) ) ) == ( 2_u64 ) ) ) );
    let mut p: (i32, i32) = (1, 2);
    let mut q: (i32, i32) = (3, 4);
    let mut f: *mut i32 = (&mut (*((p.0).as_ptr() as *mut i32)) as *mut i32);
    {
        assign!(p.0 = (*&mut q).0);
        assign!(p.1 = (*&mut q).1);
        p
    };
    assert!(((*f) == (3)));
    let alias: *mut (i32, i32) = &mut p;
    {
        assign!(p.0 = (*alias).0);
        assign!(p.1 = (*alias).1);
        p
    };
    assert!(((*f) == (3)));
    let mut a: (i32, i32) = (1, 2);
    let mut pa: *mut i32 = (&mut (*((a.0).as_ptr() as *mut i32)) as *mut i32);
    object!(b, ((i32, i32)), |b| {
        MoveConstructible::move_constructor(&raw mut (*(b)).0, (&raw mut a.0).bind_rvalue());
        MoveConstructible::move_constructor(&raw mut (*(b)).1, (&raw mut a.1).bind_rvalue());
    });
    (*pa) = 9;
    assert!(((*((b.0).as_ptr() as *mut i32)) == (1)));
    assert!(((*((a.0).as_ptr() as *mut i32)) == (9)));
    let mut d: (i32, i32) = (1, 2);
    let mut s: (i32, i32) = (3, 4);
    let mut pd: *mut i32 = (&mut (*((d.0).as_ptr() as *mut i32)) as *mut i32);
    let mut ps: *mut i32 = (&mut (*((s.0).as_ptr() as *mut i32)) as *mut i32);
    {
        assign!(d.0 = RvalueRef(s.0));
        assign!(d.1 = RvalueRef(s.1));
        d
    };
    assert!(((*pd) == (3)));
    (*ps) = 5;
    assert!(((*((d.0).as_ptr() as *mut i32)) == (3)));
    assert!(((*((s.0).as_ptr() as *mut i32)) == (5)));
    let mut w: (i64, i64) = ((1 as i64), (2 as i64));
    let mut narrow: (i32, i32) = (3, 4);
    let mut pw: *mut i64 = (&mut (*((w.0).as_ptr() as *mut i64)) as *mut i64);
    {
        {
            let (__lhs, __arg0) = (&raw mut w.0, (&narrow.0).bind_lvalue_const());
            let __arg0 = (__arg0.as_ptr() as *const i32);
            (*__lhs) = ((*__arg0) as i64);
        };
        {
            let (__lhs, __arg0) = (&raw mut w.1, (&narrow.1).bind_lvalue_const());
            let __arg0 = (__arg0.as_ptr() as *const i32);
            (*__lhs) = ((*__arg0) as i64);
        };
        w
    };
    assert!(((*pw) == (3_i64)));
    let mut m: (i32, i32) = (5, 6);
    {
        {
            let (__lhs, __arg0) = (&raw mut w.0, (&mut m.0).bind_rvalue());
            let __arg0 = (__arg0.as_ptr() as *mut i32);
            (*__lhs) = ((*__arg0) as i64);
        };
        {
            let (__lhs, __arg0) = (&raw mut w.1, (&mut m.1).bind_rvalue());
            let __arg0 = (__arg0.as_ptr() as *mut i32);
            (*__lhs) = ((*__arg0) as i64);
        };
        w
    };
    assert!(((*pw) == (5_i64)));
    (*(((*(({
        assign!(p.0 = (*&mut q).0);
        assign!(p.1 = (*&mut q).1);
        p
    })
    .as_ptr() as *mut (i32, i32)))
        .1)
        .as_ptr() as *mut i32)) = 7;
    assert!(((*((p.1).as_ptr() as *mut i32)) == (7)) && ((*((q.1).as_ptr() as *mut i32)) == (4)));
    (*(((*(({
        assign!(d.0 = RvalueRef(q.0));
        assign!(d.1 = RvalueRef(q.1));
        d
    })
    .as_ptr() as *mut (i32, i32)))
        .0)
        .as_ptr() as *mut i32)) = 8;
    assert!(((*((d.0).as_ptr() as *mut i32)) == (8)) && ((*((d.1).as_ptr() as *mut i32)) == (4)));
    (*(((*(({
        {
            let (__lhs, __arg0) = (&raw mut w.0, (&narrow.0).bind_lvalue_const());
            let __arg0 = (__arg0.as_ptr() as *const i32);
            (*__lhs) = ((*__arg0) as i64);
        };
        {
            let (__lhs, __arg0) = (&raw mut w.1, (&narrow.1).bind_lvalue_const());
            let __arg0 = (__arg0.as_ptr() as *const i32);
            (*__lhs) = ((*__arg0) as i64);
        };
        w
    })
    .as_ptr() as *mut (i64, i64)))
        .1)
        .as_ptr() as *mut i64)) = 9_i64;
    assert!(
        ((*((w.0).as_ptr() as *mut i64)) == (3_i64))
            && ((*((w.1).as_ptr() as *mut i64)) == (9_i64))
    );
    (*(((*(({
        {
            let (__lhs, __arg0) = (&raw mut w.0, (&mut narrow.0).bind_rvalue());
            let __arg0 = (__arg0.as_ptr() as *mut i32);
            (*__lhs) = ((*__arg0) as i64);
        };
        {
            let (__lhs, __arg0) = (&raw mut w.1, (&mut narrow.1).bind_rvalue());
            let __arg0 = (__arg0.as_ptr() as *mut i32);
            (*__lhs) = ((*__arg0) as i64);
        };
        w
    })
    .as_ptr() as *mut (i64, i64)))
        .0)
        .as_ptr() as *mut i64)) = 10_i64;
    assert!(((*pw) == (10_i64)) && ((*((w.1).as_ptr() as *mut i64)) == (4_i64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
