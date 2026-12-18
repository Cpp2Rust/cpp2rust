#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    object!(source, ((Option<Box<i32>>, i32)), |source| (source).write(
        (
            ({
                let mut __v: Option<Box<i32>> = ZeroInitialization::zero_init();
                (&raw mut __v).write(Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32))));
                __v
            }),
            (2)
        )
    ));
    object!(target, ((Option<Box<i32>>, i32)), |target| {
        MoveConstructible::move_constructor(
            &raw mut (*(target)).0,
            (&raw mut (source).0).bind_rvalue(),
        );
        MoveConstructible::move_constructor(
            &raw mut (*(target)).1,
            (&raw mut (source).1).bind_rvalue(),
        );
    });
    assert!(
        ((*((target).0)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (1))
    );
    assert!((((target).1) == (2)));
    assert!((((source).0).is_none()));
    assert!((((source).1) == (2)));
}
pub unsafe fn test_1() {
    object!(owner, (Option<Box<i32>>), |owner| (owner).write(Some(
        Box::from_raw((Box::leak(Box::new(3)) as *mut i32))
    )));
    object!(moved, ((Option<Box<i32>>, i32)), |moved| (moved)
        .write(((cpp_move!(&mut owner)), (1))));
    assert!(
        (((owner)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null())
    );
    assert!(
        ((*((moved).0)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (3))
    );
    assert!((((moved).1) == (1)));
    object!(text, (Vec<libc::c_char>), |text| (text).write(
        std::slice::from_raw_parts(
            (c"abc".as_ptr()),
            (0..)
                .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                .count()
                + 1
        )
        .to_vec(),
    ));
    object!(moved_text, ((Vec<libc::c_char>, i32)), |moved_text| {
        (moved_text).write(((std::mem::replace(&mut *&mut text, vec![0])), (2)))
    });
    assert!(
        (((moved_text).0) == {
            std::slice::from_raw_parts(
                (c"abc".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    object!(values, (CxxVector<i32>), |values| Constructor::constructor(
        (values),
        ((2_usize), (&mut (7)).bind_lvalue_const())
    ));
    object!(copied, ((CxxVector<i32>, i32)), |copied| (copied)
        .write((((values).clone()), (3))));
    assert!(((CxxVector::size((&values).bind_lvalue_const())) == (2_usize)));
    assert!(
        (((CxxVector::size((&mut (copied).0).bind_lvalue_const())) == (2_usize))
            && ((*CxxVector::element((&mut (copied).0).bind_lvalue(), (1_usize))) == (7)))
    );
    let mut referent: i32 = 5;
    object!(bound, ((LvalueRef<Const<i32>>, libc::c_char)), |bound| {
        (bound).write(((&mut referent).bind_lvalue_const(), ('c' as libc::c_char)))
    });
    referent = 6;
    assert!(((*((bound).0.as_ptr() as *const i32)) == (6)));
    assert!((((bound).0.as_ptr() as *const i32) == ((&mut referent as *mut i32).cast_const())));
    assert!(((((bound).1) as i32) == (('c' as libc::c_char) as i32)));
}
pub unsafe fn test_2() {
    object!(source, ((i32, Option<Box<i32>>)), |source| (source).write(
        (
            (0),
            ({
                let mut __v: Option<Box<i32>> = ZeroInitialization::zero_init();
                (&raw mut __v).write(Some(Box::from_raw((Box::leak(Box::new(81)) as *mut i32))));
                __v
            })
        )
    ));
    let mut original: *mut i32 = ((source).1)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    object!(converted, ((i64, Option<Box<i32>>)), |converted| {
        {
            let (__return, (__arg0,)) = (
                &raw mut (*(converted)).0,
                ((&mut (source).0).bind_rvalue(),),
            );
            let __arg0 = (__arg0.as_ptr() as *mut i32);
            __return.write(((*__arg0) as i64));
        };
        {
            let (__return, (__arg0,)) = (
                &raw mut (*(converted)).1,
                ((&mut (source).1).bind_rvalue(),),
            );
            let __arg0 = (__arg0.as_ptr() as *mut Option<Box<i32>>);
            (__return).write((*__arg0).take());
        };
    });
    assert!((((converted).0) == (0_i64)));
    assert!(
        ((((converted).1)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            == (original))
    );
    assert!(
        ((*((converted).1)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (81))
    );
    assert!(
        ((((source).1)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null())
    );
}
pub unsafe fn test_3() {
    object!(source, ((i32, Option<Box<i32>>)), |source| (source).write(
        (
            (4),
            ({
                let mut __v: Option<Box<i32>> = ZeroInitialization::zero_init();
                (&raw mut __v).write(Some(Box::from_raw((Box::leak(Box::new(9)) as *mut i32))));
                __v
            })
        )
    ));
    let mut original: *mut i32 = ((source).1)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    object!(target, ((i64, Option<Box<i32>>)), |target| {
        DefaultConstructible::default_constructor((target))
    });
    {
        {
            let (__lhs, __arg0) = (&raw mut (target).0, (&mut (source).0).bind_rvalue());
            let __arg0 = (__arg0.as_ptr() as *mut i32);
            (*__lhs) = ((*__arg0) as i64);
        };
        {
            let (__lhs, __arg0) = (&raw mut (target).1, (&mut (source).1).bind_rvalue());
            let __arg0 = (__arg0.as_ptr() as *mut Option<Box<i32>>);
            {
                (*__lhs) = (*__arg0).take();
            };
        };
    };
    assert!((((target).0) == (4_i64)));
    assert!(
        ((((target).1)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            == (original))
    );
    assert!(
        ((*((target).1)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (9))
    );
    assert!(
        ((((source).1)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null())
    );
}
pub unsafe fn test_4() {
    object!(a, ((i32, i32)), |a| (a).write(((1), (2))));
    object!(b, ((i32, i32)), |b| (b).write(((1), (3))));
    object!(c, ((i32, i32)), |c| (c).write(((2), (0))));
    assert!(
        (!(Cpp17EqualityComparable::is_equal(
            (&(a).0).bind_lvalue_const(),
            (&(b).0).bind_lvalue_const()
        ) && Cpp17EqualityComparable::is_equal(
            (&(a).1).bind_lvalue_const(),
            (&(b).1).bind_lvalue_const(),
        )))
    );
    assert!(
        (!(!(Cpp17EqualityComparable::is_equal(
            (&(a).0).bind_lvalue_const(),
            (&(a).0).bind_lvalue_const()
        ) && Cpp17EqualityComparable::is_equal(
            (&(a).1).bind_lvalue_const(),
            (&(a).1).bind_lvalue_const(),
        ))))
    );
    assert!(
        (LessThanComparable::is_less((&mut a).bind_lvalue_const(), (&mut b).bind_lvalue_const()))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less((&mut b).bind_lvalue_const(), (&mut c).bind_lvalue_const()))
    );
    assert!(
        (!LessThanComparable::is_less((&mut a).bind_lvalue_const(), (&mut a).bind_lvalue_const()))
    );
    assert!(
        (!(!LessThanComparable::is_less(
            (&mut b).bind_lvalue_const(),
            (&mut c).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less((&mut b).bind_lvalue_const(), (&mut c).bind_lvalue_const()))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))
    );
    assert!(
        (!LessThanComparable::is_less((&mut c).bind_lvalue_const(), (&mut a).bind_lvalue_const()))
    );
    assert!(
        (!(!LessThanComparable::is_less(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))
    );
    let mut ordered: bool =
        (LessThanComparable::is_less((&mut a).bind_lvalue_const(), (&mut b).bind_lvalue_const()))
            && (LessThanComparable::is_less(
                (&mut b).bind_lvalue_const(),
                (&mut c).bind_lvalue_const(),
            ));
    assert!((ordered));
}
pub unsafe fn test_5() {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    object!(to_x, ((LvalueRef<i32>, i32)), |to_x| (to_x)
        .write(((&mut x).bind_lvalue(), (0))));
    object!(to_y, ((LvalueRef<i32>, i32)), |to_y| (to_y)
        .write(((&mut y).bind_lvalue(), (5))));
    {
        assign!((to_x).0 = (*(&mut to_y)).0);
        assign!((to_x).1 = (*(&mut to_y)).1);
    };
    assert!(((x) == (2)));
    assert!((((to_x).0.as_ptr() as *mut i32) == (&mut x as *mut i32)));
    assert!((((to_x).1) == (5)));
    y = 9;
    assert!(((*((to_x).0.as_ptr() as *mut i32)) == (2)));
    let mut u: i32 = 1;
    let mut v: i32 = 2;
    object!(at_u, ((*mut i32, i32)), |at_u| (at_u)
        .write(((&mut u as *mut i32), (0))));
    object!(at_v, ((*mut i32, i32)), |at_v| (at_v)
        .write(((&mut v as *mut i32), (5))));
    {
        assign!((at_u).0 = (*(&mut at_v)).0);
        assign!((at_u).1 = (*(&mut at_v)).1);
    };
    assert!(((u) == (1)));
    assert!((((at_u).0) == (&mut v as *mut i32)));
}
pub unsafe fn test_6() {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    object!(to_x, ((LvalueRef<i32>, i32)), |to_x| (to_x)
        .write(((&mut x).bind_lvalue(), (0))));
    object!(to_y, ((LvalueRef<i32>, i32)), |to_y| (to_y)
        .write(((&mut y).bind_lvalue(), (5))));
    {
        assign!((to_x).0 = RvalueRef((to_y).0));
        assign!((to_x).1 = RvalueRef((to_y).1));
    };
    assert!(((x) == (2)));
    assert!(((y) == (2)));
    assert!((((to_x).0.as_ptr() as *mut i32) == (&mut x as *mut i32)));
}
pub unsafe fn test_7() {
    let mut x: i32 = 4;
    let mut y: i32 = 4;
    object!(to_x, ((LvalueRef<i32>, i32)), |to_x| (to_x)
        .write(((&mut x).bind_lvalue(), (0))));
    object!(to_y, ((LvalueRef<i32>, i32)), |to_y| (to_y)
        .write(((&mut y).bind_lvalue(), (0))));
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&(to_x).0).bind_lvalue_const(),
            (&(to_y).0).bind_lvalue_const()
        ) && Cpp17EqualityComparable::is_equal(
            (&(to_x).1).bind_lvalue_const(),
            (&(to_y).1).bind_lvalue_const(),
        ))
    );
    y = 5;
    assert!(
        (!(Cpp17EqualityComparable::is_equal(
            (&(to_x).0).bind_lvalue_const(),
            (&(to_y).0).bind_lvalue_const()
        ) && Cpp17EqualityComparable::is_equal(
            (&(to_x).1).bind_lvalue_const(),
            (&(to_y).1).bind_lvalue_const(),
        )))
    );
}
pub unsafe fn test_8() {
    let mut x: i32 = 1;
    object!(to_x, ((LvalueRef<i32>, i32)), |to_x| (to_x)
        .write(((&mut x).bind_lvalue(), (0))));
    (*((*(to_x).get_mut::<0>()).as_ptr() as *mut i32)) = 7;
    assert!(((x) == (7)));
    (*(to_x).get_mut::<1>()) = 3;
    assert!((((to_x).1) == (3)));
}
pub unsafe fn test_9() {
    let mut x: i32 = 1;
    object!(read_only, ((LvalueRef<Const<i32>>, i32)), |read_only| {
        (read_only).write(((&mut x).bind_lvalue_const(), (0)))
    });
    x = 5;
    assert!(((*((read_only).0.as_ptr() as *const i32)) == (5)));
    assert!((((read_only).0.as_ptr() as *const i32) == ((&mut x as *mut i32).cast_const())));
}
pub unsafe fn test_10() {
    let mut x: i32 = 2;
    object!(owned, ((RvalueRef<i32>, i32)), |owned| (owned)
        .write(((&mut x).bind_rvalue(), (0))));
    (*((owned).0.as_ptr() as *mut i32)) = 7;
    assert!(((x) == (7)));
    assert!((((owned).0.as_ptr() as *mut i32) == (&mut x as *mut i32)));
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    object!(to_a, ((RvalueRef<i32>, i32)), |to_a| (to_a)
        .write(((&mut a).bind_rvalue(), (0))));
    object!(to_b, ((RvalueRef<i32>, i32)), |to_b| (to_b)
        .write(((&mut b).bind_rvalue(), (0))));
    {
        assign!((to_a).0 = RvalueRef((to_b).0));
        assign!((to_a).1 = RvalueRef((to_b).1));
    };
    assert!(((a) == (2)));
    assert!((((to_a).0.as_ptr() as *mut i32) == (&mut a as *mut i32)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_2();
    test_3();
    test_4();
    test_5();
    test_6();
    test_7();
    test_8();
    test_9();
    test_10();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
