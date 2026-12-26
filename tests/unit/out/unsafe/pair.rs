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
    let mut p1: (f64, i32) = ((1 as f64), (2));
    assert!(
        ((*(((&raw const (*(&mut p1 as *const (f64, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut f64))
            == (1_f64))
    );
    assert!(
        ((*(((&raw const (*(&mut p1 as *const (f64, i32))).1).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (2))
    );
    let mut p2: (f64, i32) = ((3 as f64), (4));
    assert!(
        ((*(((&raw const (*(&mut p2 as *const (f64, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut f64))
            == (3_f64))
    );
    assert!(
        ((*(((&raw const (*(&mut p2 as *const (f64, i32))).1).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (4))
    );
    object!(p3, ((f64, i32)), |p3| Constructor::construct(
        (p3),
        ((&mut (((5), (6)))).bind_rvalue(),)
    ));
    assert!(
        ((*(((&raw const (*(&mut p3 as *const (f64, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut f64))
            == (5_f64))
    );
    assert!(
        ((*(((&raw const (*(&mut p3 as *const (f64, i32))).1).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (6))
    );
    let arr: [i32; 2] = [1, 2];
    let mut n: u32 = 2_u32;
    object!(
        const_ptr_pairs,
        (CxxVector<(*const i32, u64)>),
        |const_ptr_pairs| Constructor::construct((const_ptr_pairs), ((1_usize),))
    );
    {
        temporary!(__tmp_1: (*const i32, u32) = ZeroInitialization::zero_init());
        match (
            (temporary!(__tmp_1 = ((arr.as_ptr().offset((1) as isize)), (n)))
                as *mut (*const i32, u32)),
        ) {
            (__tmp_0,) => AssignableFrom::assign_from(
                ((CxxVector::element((&mut const_ptr_pairs).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut (*const i32, u64))
                    .bind_lvalue(),
                (__tmp_0).bind_rvalue(),
            ),
        }
    };
    assert!(
        (((*(*(((&raw const (*(((CxxVector::element(
            (&mut const_ptr_pairs).bind_lvalue(),
            (0_usize)
        ))
        .as_ptr() as *mut (*const i32, u64))
            as *const (*const i32, u64)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *mut *const i32)))
            == (2))
            && ((*(((&raw const (*(((CxxVector::element(
                (&mut const_ptr_pairs).bind_lvalue(),
                (0_usize)
            ))
            .as_ptr() as *mut (*const i32, u64))
                as *const (*const i32, u64)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut u64))
                == (2_u64)))
    );
    let mut p: (i32, i32) = ((1), (2));
    let mut q: (i32, i32) = ((3), (4));
    let mut f: *mut i32 = (&mut (*(((&raw const (*(&mut p as *const (i32, i32))).0)
        .bind_lvalue_const())
    .as_ptr() as *mut i32)) as *mut i32);
    CopyAssignable::copy_assign((&mut p).bind_lvalue(), (&mut q).bind_lvalue_const());
    assert!(((*f) == (3)));
    let alias: *mut (i32, i32) = &mut p;
    CopyAssignable::copy_assign((&mut p).bind_lvalue(), (alias).bind_lvalue_const());
    assert!(((*f) == (3)));
    let mut a: (i32, i32) = ((1), (2));
    let mut pa: *mut i32 = (&mut (*(((&raw const (*(&mut a as *const (i32, i32))).0)
        .bind_lvalue_const())
    .as_ptr() as *mut i32)) as *mut i32);
    object!(b, ((i32, i32)), |b| Constructor::construct(
        (b),
        ((&mut a).bind_rvalue(),)
    ));
    (*pa) = 9;
    assert!(
        ((*(((&raw const (*(&mut b as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (1))
    );
    assert!(
        ((*(((&raw const (*(&mut a as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (9))
    );
    let mut d: (i32, i32) = ((1), (2));
    let mut s: (i32, i32) = ((3), (4));
    let mut pd: *mut i32 = (&mut (*(((&raw const (*(&mut d as *const (i32, i32))).0)
        .bind_lvalue_const())
    .as_ptr() as *mut i32)) as *mut i32);
    let mut ps: *mut i32 = (&mut (*(((&raw const (*(&mut s as *const (i32, i32))).0)
        .bind_lvalue_const())
    .as_ptr() as *mut i32)) as *mut i32);
    MoveAssignable::move_assign((&mut d).bind_lvalue(), (&mut s).bind_rvalue());
    assert!(((*pd) == (3)));
    (*ps) = 5;
    assert!(
        ((*(((&raw const (*(&mut d as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (3))
    );
    assert!(
        ((*(((&raw const (*(&mut s as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (5))
    );
    let mut w: (i64, i64) = ((1 as i64), (2 as i64));
    let mut narrow: (i32, i32) = ((3), (4));
    let mut pw: *mut i64 = (&mut (*(((&raw const (*(&mut w as *const (i64, i64))).0)
        .bind_lvalue_const())
    .as_ptr() as *mut i64)) as *mut i64);
    AssignableFrom::assign_from((&mut w).bind_lvalue(), (&mut narrow).bind_lvalue_const());
    assert!(((*pw) == (3_i64)));
    let mut m: (i32, i32) = ((5), (6));
    AssignableFrom::assign_from((&mut w).bind_lvalue(), (&mut m).bind_rvalue());
    assert!(((*pw) == (5_i64)));
    (*(((&raw const (*(((CopyAssignable::copy_assign(
        (&mut p).bind_lvalue(),
        (&mut q).bind_lvalue_const(),
    ))
    .as_ptr() as *mut (i32, i32)) as *const (i32, i32)))
        .1)
        .bind_lvalue_const())
    .as_ptr() as *mut i32)) = 7;
    assert!(
        (((*(((&raw const (*(&mut p as *const (i32, i32))).1).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (7))
            && ((*(((&raw const (*(&mut q as *const (i32, i32))).1).bind_lvalue_const()).as_ptr()
                as *mut i32))
                == (4)))
    );
    (*(((&raw const (*(((MoveAssignable::move_assign(
        (&mut d).bind_lvalue(),
        (&mut q).bind_rvalue(),
    ))
    .as_ptr() as *mut (i32, i32)) as *const (i32, i32)))
        .0)
        .bind_lvalue_const())
    .as_ptr() as *mut i32)) = 8;
    assert!(
        (((*(((&raw const (*(&mut d as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (8))
            && ((*(((&raw const (*(&mut d as *const (i32, i32))).1).bind_lvalue_const()).as_ptr()
                as *mut i32))
                == (4)))
    );
    (*(((&raw const (*(((AssignableFrom::assign_from(
        (&mut w).bind_lvalue(),
        (&mut narrow).bind_lvalue_const(),
    ))
    .as_ptr() as *mut (i64, i64)) as *const (i64, i64)))
        .1)
        .bind_lvalue_const())
    .as_ptr() as *mut i64)) = 9_i64;
    assert!(
        (((*(((&raw const (*(&mut w as *const (i64, i64))).0).bind_lvalue_const()).as_ptr()
            as *mut i64))
            == (3_i64))
            && ((*(((&raw const (*(&mut w as *const (i64, i64))).1).bind_lvalue_const()).as_ptr()
                as *mut i64))
                == (9_i64)))
    );
    (*(((&raw const (*(((AssignableFrom::assign_from(
        (&mut w).bind_lvalue(),
        (&mut narrow).bind_rvalue(),
    ))
    .as_ptr() as *mut (i64, i64)) as *const (i64, i64)))
        .0)
        .bind_lvalue_const())
    .as_ptr() as *mut i64)) = 10_i64;
    assert!(
        (((*pw) == (10_i64))
            && ((*(((&raw const (*(&mut w as *const (i64, i64))).1).bind_lvalue_const()).as_ptr()
                as *mut i64))
                == (4_i64)))
    );
    object!(pairs, (CxxVector<(i32, i32)>), |pairs| {
        Constructor::construct(
            (pairs),
            ((&mut (CxxInitializerList::new(
                (&mut ([((1), (2)), ((3), (4))]) as *const (i32, i32)),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    let mut first: *mut i32 =
        (&mut (*(((&raw const (*(((CxxVector::element((&mut pairs).bind_lvalue(), (0_usize)))
            .as_ptr() as *mut (i32, i32)) as *const (i32, i32)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *mut i32)) as *mut i32);
    {
        temporary!(__tmp_2: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut pairs).bind_lvalue(),
            (temporary!(
                __tmp_2,
                Constructor::construct(
                    (&raw mut __tmp_2),
                    ((&mut (CxxVector::begin((&mut pairs).bind_lvalue()))).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    assert!(
        (((*first) == (3))
            && ((*(((&raw const (*(((CxxVector::element((&mut pairs).bind_lvalue(), (0_usize)))
                .as_ptr() as *mut (i32, i32))
                as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (4)))
    );
    (*first) = 5;
    assert!(
        ((*(((&raw const (*(((CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).as_ptr()
            as *mut (i32, i32)) as *const (i32, i32)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (5))
    );
    let mut left: (i32, i32) = ((1), (2));
    let mut right: (i32, i32) = ((3), (4));
    let mut pl: *mut i32 = (&mut (*(((&raw const (*(&mut left as *const (i32, i32))).0)
        .bind_lvalue_const())
    .as_ptr() as *mut i32)) as *mut i32);
    let mut pr: *mut i32 = (&mut (*(((&raw const (*(&mut right as *const (i32, i32))).0)
        .bind_lvalue_const())
    .as_ptr() as *mut i32)) as *mut i32);
    swap((&mut left).bind_lvalue(), (&mut right).bind_lvalue());
    assert!((((*pl) == (3)) && ((*pr) == (1))));
    assert!(
        (((*(((&raw const (*(&mut left as *const (i32, i32))).1).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (4))
            && ((*(((&raw const (*(&mut right as *const (i32, i32))).1).bind_lvalue_const())
                .as_ptr() as *mut i32))
                == (2)))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
