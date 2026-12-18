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
    let mut source: (Option<Box<i32>>, i32) = (
        (Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32)))),
        (2),
    );
    let _dtor_source = std::mem::DropGuard::new(&raw mut source, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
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
        ((*(((*(((&raw const (*(&mut target as *const (Option<Box<i32>>, i32))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Option<Box<i32>>))
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
            .bind_lvalue())
        .as_ptr() as *mut i32))
            == (1))
    );
    assert!(
        ((*(((&raw const (*(&mut target as *const (Option<Box<i32>>, i32))).1).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (2))
    );
    assert!(((( * (((&raw const (*((& mut source  as *const (Option<Box<i32>>, i32)))).0).bind_lvalue_const()).as_ptr() as *mut Option<Box<i32>> ) ) ).is_none() ));
    assert!(
        ((*(((&raw const (*(&mut source as *const (Option<Box<i32>>, i32))).1).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (2))
    );
}
pub unsafe fn test_1() {
    let mut owner: Option<Box<i32>> = Some(Box::from_raw((Box::leak(Box::new(3)) as *mut i32)));
    let _dtor_owner = std::mem::DropGuard::new(&raw mut owner, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut moved: (Option<Box<i32>>, i32) = ((cpp_move!(&mut owner)), (1));
    let _dtor_moved = std::mem::DropGuard::new(&raw mut moved, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        (((owner)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null())
    );
    assert!(
        ((*(((*(((&raw const (*(&mut moved as *const (Option<Box<i32>>, i32))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Option<Box<i32>>))
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
            .bind_lvalue())
        .as_ptr() as *mut i32))
            == (3))
    );
    assert!(
        ((*(((&raw const (*(&mut moved as *const (Option<Box<i32>>, i32))).1).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (1))
    );
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"abc".as_ptr()),
        (0..)
            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = std::mem::DropGuard::new(&raw mut text, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut moved_text: (Vec<libc::c_char>, i32) =
        ((std::mem::replace(&mut *&mut text, vec![0])), (2));
    let _dtor_moved_text = std::mem::DropGuard::new(&raw mut moved_text, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        ((*(((&raw const (*(&mut moved_text as *const (Vec<libc::c_char>, i32))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Vec<libc::c_char>))
            == {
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
    let mut copied: (CxxVector<i32>, i32) = (((values).clone()), (3));
    let _dtor_copied = std::mem::DropGuard::new(&raw mut copied, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(((CxxVector::size((&values).bind_lvalue_const())) == (2_usize)));
    assert!(
        (((CxxVector::size(
            (&mut (*(((&raw const (*(&mut copied as *const (CxxVector<i32>, i32))).0)
                .bind_lvalue_const())
            .as_ptr() as *mut CxxVector<i32>)))
                .bind_lvalue_const()
        )) == (2_usize))
            && ((*((CxxVector::element(
                (&mut (*(((&raw const (*(&mut copied as *const (CxxVector<i32>, i32))).0)
                    .bind_lvalue_const())
                .as_ptr() as *mut CxxVector<i32>)))
                    .bind_lvalue(),
                (1_usize)
            )
            .bind_lvalue())
            .as_ptr() as *mut i32))
                == (7)))
    );
    let mut referent: i32 = 5;
    let mut bound: (LvalueRef<Const<i32>>, libc::c_char) =
        ((&mut referent).bind_lvalue_const(), ('c' as libc::c_char));
    referent = 6;
    assert!(
        ((*(((&raw const (*(&mut bound as *const (LvalueRef<Const<i32>>, libc::c_char))).0)
            .bind_lvalue_const())
        .as_ptr() as *const i32))
            == (6))
    );
    assert!(
        ((((&raw const (*(&mut bound as *const (LvalueRef<Const<i32>>, libc::c_char))).0)
            .bind_lvalue_const())
        .as_ptr() as *const i32)
            == ((&mut referent as *mut i32).cast_const()))
    );
    assert!(
        (((*(((&raw const (*(&mut bound as *const (LvalueRef<Const<i32>>, libc::c_char))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut libc::c_char)) as i32)
            == (('c' as libc::c_char) as i32))
    );
}
pub unsafe fn test_2() {
    let mut source: (i32, Option<Box<i32>>) = (
        (0),
        (Some(Box::from_raw((Box::leak(Box::new(81)) as *mut i32)))),
    );
    let _dtor_source = std::mem::DropGuard::new(&raw mut source, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut original: *mut i32 =
        (*(((&raw const (*(&mut source as *const (i32, Option<Box<i32>>))).1).bind_lvalue_const())
            .as_ptr() as *mut Option<Box<i32>>))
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
            __return.write((*__arg0).take());
        };
    });
    assert!(
        ((*(((&raw const (*(&mut converted as *const (i64, Option<Box<i32>>))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut i64))
            == (0_i64))
    );
    assert!(
        (((*(((&raw const (*(&mut converted as *const (i64, Option<Box<i32>>))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut Option<Box<i32>>))
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            == (original))
    );
    assert!(
        ((*(((*(((&raw const (*(&mut converted as *const (i64, Option<Box<i32>>))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut Option<Box<i32>>))
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
            .bind_lvalue())
        .as_ptr() as *mut i32))
            == (81))
    );
    assert!((( (( * (((&raw const (*((& mut source  as *const (i32, Option<Box<i32>>)))).1).bind_lvalue_const()).as_ptr() as *mut Option<Box<i32>> ) ) ).as_deref_mut().map_or(::std::ptr::null_mut(), |v| v as *mut i32 ) ).is_null() ));
}
pub unsafe fn test_3() {
    let mut source: (i32, Option<Box<i32>>) = (
        (4),
        (Some(Box::from_raw((Box::leak(Box::new(9)) as *mut i32)))),
    );
    let _dtor_source = std::mem::DropGuard::new(&raw mut source, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut original: *mut i32 =
        (*(((&raw const (*(&mut source as *const (i32, Option<Box<i32>>))).1).bind_lvalue_const())
            .as_ptr() as *mut Option<Box<i32>>))
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    let mut target: (i64, Option<Box<i32>>) = (0_i64, None);
    let _dtor_target = std::mem::DropGuard::new(&raw mut target, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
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
                (&raw mut (*__lhs)).bind_lvalue()
            };
        };
        (&raw mut (target)).bind_lvalue()
    };
    assert!(
        ((*(((&raw const (*(&mut target as *const (i64, Option<Box<i32>>))).0).bind_lvalue_const())
            .as_ptr() as *mut i64))
            == (4_i64))
    );
    assert!((( ( (( * (((&raw const (*((& mut target  as *const (i64, Option<Box<i32>>)))).1).bind_lvalue_const()).as_ptr() as *mut Option<Box<i32>> ) ) ).as_deref_mut().map_or(::std::ptr::null_mut(), |v| v as *mut i32 ) ) == ( original ) ) ));
    assert!(
        ((*(((*(((&raw const (*(&mut target as *const (i64, Option<Box<i32>>))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut Option<Box<i32>>))
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
            .bind_lvalue())
        .as_ptr() as *mut i32))
            == (9))
    );
    assert!((( (( * (((&raw const (*((& mut source  as *const (i32, Option<Box<i32>>)))).1).bind_lvalue_const()).as_ptr() as *mut Option<Box<i32>> ) ) ).as_deref_mut().map_or(::std::ptr::null_mut(), |v| v as *mut i32 ) ).is_null() ));
}
pub unsafe fn test_4() {
    let mut a: (i32, i32) = ((1), (2));
    let mut b: (i32, i32) = ((1), (3));
    let mut c: (i32, i32) = ((2), (0));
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
    let mut to_x: (LvalueRef<i32>, i32) = ((&mut x).bind_lvalue(), (0));
    let mut to_y: (LvalueRef<i32>, i32) = ((&mut y).bind_lvalue(), (5));
    {
        assign!((to_x).0 = (*(&mut to_y)).0);
        assign!((to_x).1 = (*(&mut to_y)).1);
        (&raw mut (to_x)).bind_lvalue()
    };
    assert!(((x) == (2)));
    assert!(
        ((((&raw const (*(&mut to_x as *const (LvalueRef<i32>, i32))).0).bind_lvalue_const())
            .as_ptr() as *mut i32)
            == (&mut x as *mut i32))
    );
    assert!(
        ((*(((&raw const (*(&mut to_x as *const (LvalueRef<i32>, i32))).1).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (5))
    );
    y = 9;
    assert!(
        ((*(((&raw const (*(&mut to_x as *const (LvalueRef<i32>, i32))).0).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (2))
    );
    let mut u: i32 = 1;
    let mut v: i32 = 2;
    let mut at_u: (*mut i32, i32) = ((&mut u as *mut i32), (0));
    let mut at_v: (*mut i32, i32) = ((&mut v as *mut i32), (5));
    {
        assign!((at_u).0 = (*(&mut at_v)).0);
        assign!((at_u).1 = (*(&mut at_v)).1);
        (&raw mut (at_u)).bind_lvalue()
    };
    assert!(((u) == (1)));
    assert!(
        ((*(((&raw const (*(&mut at_u as *const (*mut i32, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut *mut i32))
            == (&mut v as *mut i32))
    );
}
pub unsafe fn test_6() {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    let mut to_x: (LvalueRef<i32>, i32) = ((&mut x).bind_lvalue(), (0));
    let mut to_y: (LvalueRef<i32>, i32) = ((&mut y).bind_lvalue(), (5));
    {
        assign!((to_x).0 = RvalueRef((to_y).0));
        assign!((to_x).1 = RvalueRef((to_y).1));
        (&raw mut (to_x)).bind_lvalue()
    };
    assert!(((x) == (2)));
    assert!(((y) == (2)));
    assert!(
        ((((&raw const (*(&mut to_x as *const (LvalueRef<i32>, i32))).0).bind_lvalue_const())
            .as_ptr() as *mut i32)
            == (&mut x as *mut i32))
    );
}
pub unsafe fn test_7() {
    let mut x: i32 = 4;
    let mut y: i32 = 4;
    let mut to_x: (LvalueRef<i32>, i32) = ((&mut x).bind_lvalue(), (0));
    let mut to_y: (LvalueRef<i32>, i32) = ((&mut y).bind_lvalue(), (0));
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
    let mut to_x: (LvalueRef<i32>, i32) = ((&mut x).bind_lvalue(), (0));
    (*(((to_x).get_mut::<0>().bind_lvalue()).as_ptr() as *mut i32)) = 7;
    assert!(((x) == (7)));
    (*(((to_x).get_mut::<1>().bind_lvalue()).as_ptr() as *mut i32)) = 3;
    assert!(
        ((*(((&raw const (*(&mut to_x as *const (LvalueRef<i32>, i32))).1).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (3))
    );
}
pub unsafe fn test_9() {
    let mut x: i32 = 1;
    let mut read_only: (LvalueRef<Const<i32>>, i32) = ((&mut x).bind_lvalue_const(), (0));
    x = 5;
    assert!(
        ((*(((&raw const (*(&mut read_only as *const (LvalueRef<Const<i32>>, i32))).0)
            .bind_lvalue_const())
        .as_ptr() as *const i32))
            == (5))
    );
    assert!(
        ((((&raw const (*(&mut read_only as *const (LvalueRef<Const<i32>>, i32))).0)
            .bind_lvalue_const())
        .as_ptr() as *const i32)
            == ((&mut x as *mut i32).cast_const()))
    );
}
pub unsafe fn test_10() {
    let mut x: i32 = 2;
    let mut owned: (RvalueRef<i32>, i32) = ((&mut x).bind_rvalue(), (0));
    (*(((&raw const (*(&mut owned as *const (RvalueRef<i32>, i32))).0).bind_lvalue_const()).as_ptr()
        as *mut i32)) = 7;
    assert!(((x) == (7)));
    assert!(
        ((((&raw const (*(&mut owned as *const (RvalueRef<i32>, i32))).0).bind_lvalue_const())
            .as_ptr() as *mut i32)
            == (&mut x as *mut i32))
    );
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let mut to_a: (RvalueRef<i32>, i32) = ((&mut a).bind_rvalue(), (0));
    let mut to_b: (RvalueRef<i32>, i32) = ((&mut b).bind_rvalue(), (0));
    {
        assign!((to_a).0 = RvalueRef((to_b).0));
        assign!((to_a).1 = RvalueRef((to_b).1));
        (&raw mut (to_a)).bind_lvalue()
    };
    assert!(((a) == (2)));
    assert!(
        ((((&raw const (*(&mut to_a as *const (RvalueRef<i32>, i32))).0).bind_lvalue_const())
            .as_ptr() as *mut i32)
            == (&mut a as *mut i32))
    );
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
