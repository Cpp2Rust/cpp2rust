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
    object!(p1, ((f64, i32)), |p1| (p1).write(((1 as f64), (2))));
    assert!((((p1).0) == (1_f64)));
    assert!((((p1).1) == (2)));
    object!(p2, ((f64, i32)), |p2| (p2).write(((3 as f64), (4))));
    assert!((((p2).0) == (3_f64)));
    assert!((((p2).1) == (4)));
    object!(p3, ((f64, i32)), |p3| {
        temporary!(__tmp_0: (i32, i32) = ZeroInitialization::zero_init());
        Constructor::construct(
            (p3),
            ((temporary!(__tmp_0, (&raw mut __tmp_0).write(((5), (6))))).bind_rvalue(),),
        )
    });
    assert!((((p3).0) == (5_f64)));
    assert!((((p3).1) == (6)));
    let arr: [i32; 2] = [1, 2];
    let mut n: u32 = 2_u32;
    object!(
        const_ptr_pairs,
        (CxxVector<(*const i32, u64)>),
        |const_ptr_pairs| Constructor::construct((const_ptr_pairs), ((1_usize),))
    );
    {
        temporary!(__tmp_2: (*const i32, u32) = ZeroInitialization::zero_init());
        match ((temporary!(
            __tmp_2,
            (&raw mut __tmp_2).write(((arr.as_ptr().offset((1) as isize)), (n)))
        ) as *mut (*const i32, u32)),)
        {
            (__tmp_1,) => AssignableFrom::assign_from(
                (&mut *CxxVector::element((&mut const_ptr_pairs).bind_lvalue(), (0_usize)))
                    .bind_lvalue(),
                (__tmp_1).bind_rvalue(),
            )
            .as_ptr(),
        }
    };
    assert!(
        (((*(*CxxVector::element((&mut const_ptr_pairs).bind_lvalue(), (0_usize))).0) == (2))
            && (((*CxxVector::element((&mut const_ptr_pairs).bind_lvalue(), (0_usize))).1)
                == (2_u64)))
    );
    object!(p, ((i32, i32)), |p| (p).write(((1), (2))));
    object!(q, ((i32, i32)), |q| (q).write(((3), (4))));
    let mut f: *mut i32 = (&mut (p).0 as *mut i32);
    CopyAssignable::copy_assign((&mut p).bind_lvalue(), (&mut q).bind_lvalue_const()).as_ptr();
    assert!(((*f) == (3)));
    let alias: *mut (i32, i32) = &mut p;
    CopyAssignable::copy_assign((&mut p).bind_lvalue(), (alias).bind_lvalue_const()).as_ptr();
    assert!(((*f) == (3)));
    object!(a, ((i32, i32)), |a| (a).write(((1), (2))));
    let mut pa: *mut i32 = (&mut (a).0 as *mut i32);
    object!(b, ((i32, i32)), |b| Constructor::construct(
        (b),
        ((&mut a).bind_rvalue(),)
    ));
    (*pa) = 9;
    assert!((((b).0) == (1)));
    assert!((((a).0) == (9)));
    object!(d, ((i32, i32)), |d| (d).write(((1), (2))));
    object!(s, ((i32, i32)), |s| (s).write(((3), (4))));
    let mut pd: *mut i32 = (&mut (d).0 as *mut i32);
    let mut ps: *mut i32 = (&mut (s).0 as *mut i32);
    MoveAssignable::move_assign((&mut d).bind_lvalue(), (&mut s).bind_rvalue()).as_ptr();
    assert!(((*pd) == (3)));
    (*ps) = 5;
    assert!((((d).0) == (3)));
    assert!((((s).0) == (5)));
    object!(w, ((i64, i64)), |w| (w).write(((1 as i64), (2 as i64))));
    object!(narrow, ((i32, i32)), |narrow| (narrow).write(((3), (4))));
    let mut pw: *mut i64 = (&mut (w).0 as *mut i64);
    AssignableFrom::assign_from((&mut w).bind_lvalue(), (&mut narrow).bind_lvalue_const()).as_ptr();
    assert!(((*pw) == (3_i64)));
    object!(m, ((i32, i32)), |m| (m).write(((5), (6))));
    AssignableFrom::assign_from((&mut w).bind_lvalue(), (&mut m).bind_rvalue()).as_ptr();
    assert!(((*pw) == (5_i64)));
    (*CopyAssignable::copy_assign((&mut p).bind_lvalue(), (&mut q).bind_lvalue_const()).as_ptr())
        .1 = 7;
    assert!(((((p).1) == (7)) && (((q).1) == (4))));
    (*MoveAssignable::move_assign((&mut d).bind_lvalue(), (&mut q).bind_rvalue()).as_ptr()).0 = 8;
    assert!(((((d).0) == (8)) && (((d).1) == (4))));
    (*AssignableFrom::assign_from((&mut w).bind_lvalue(), (&mut narrow).bind_lvalue_const())
        .as_ptr())
    .1 = 9_i64;
    assert!(((((w).0) == (3_i64)) && (((w).1) == (9_i64))));
    (*AssignableFrom::assign_from((&mut w).bind_lvalue(), (&mut narrow).bind_rvalue()).as_ptr())
        .0 = 10_i64;
    assert!((((*pw) == (10_i64)) && (((w).1) == (4_i64))));
    object!(pairs, (CxxVector<(i32, i32)>), |pairs| {
        temporary!(__tmp_3: [ (i32, i32) ; 2] = ZeroInitialization::zero_init());
        Constructor::construct(
            (pairs),
            ((&mut (CxxInitializerList::new(
                (temporary!(__tmp_3, {
                    (&raw mut (*&raw mut __tmp_3)[0]).write(((1), (2)));
                    (&raw mut (*&raw mut __tmp_3)[1]).write(((3), (4)));
                }) as *const (i32, i32)),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    let mut first: *mut i32 =
        (&mut (*CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).0 as *mut i32);
    {
        temporary!(__tmp_5: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::erase(
                (&mut pairs).bind_lvalue(),
                (temporary!(
                    __tmp_4,
                    Constructor::construct(
                        (&raw mut __tmp_4),
                        ((temporary!(
                            __tmp_5,
                            (&raw mut __tmp_5).write(CxxVector::begin((&mut pairs).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    assert!(
        (((*first) == (3))
            && (((*CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).1) == (4)))
    );
    (*first) = 5;
    assert!((((*CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).0) == (5)));
    object!(left, ((i32, i32)), |left| (left).write(((1), (2))));
    object!(right, ((i32, i32)), |right| (right).write(((3), (4))));
    let mut pl: *mut i32 = (&mut (left).0 as *mut i32);
    let mut pr: *mut i32 = (&mut (right).0 as *mut i32);
    swap((&mut left).bind_lvalue(), (&mut right).bind_lvalue());
    assert!((((*pl) == (3)) && ((*pr) == (1))));
    assert!(((((left).1) == (4)) && (((right).1) == (2))));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
