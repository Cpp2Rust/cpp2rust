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
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut x: i32 = (*CxxVector::element((&mut v).bind_lvalue(), (1_usize)));
    assert!(((x) == (2)));
}
pub unsafe fn test_1() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(a, (CxxAllocator<i32>), |a| Constructor::construct(
        (a),
        (CxxVector::get_allocator((&mut v).bind_lvalue_const()),)
    ));
    object!(w, (CxxVector<i32>), |w| Constructor::construct(
        (w),
        (
            (2_usize),
            (&mut (5)).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )
    ));
    assert!(
        (((CxxVector::size((&mut w).bind_lvalue_const())) == (2_usize))
            && ((*CxxVector::element((&mut w).bind_lvalue(), (1_usize))) == (5)))
    );
}
pub unsafe fn test_2() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut p: *mut i32 = CxxVector::data((&mut v).bind_lvalue());
    (*p) = 7;
    assert!(((*CxxVector::element((&mut v).bind_lvalue(), (0_usize))) == (7)));
    p.prefix_inc();
    assert!(((*p) == (2)));
}
pub unsafe fn test_3() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut p: *const i32 = CxxVector::data_const((&v).bind_lvalue_const());
    assert!((((*p.offset((0) as isize)) == (1)) && ((*p.offset((2) as isize)) == (3))));
}
pub unsafe fn test_4() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let r: *mut i32 = &mut (*CxxVector::element((&mut v).bind_lvalue(), (1_usize)));
    (*r) = 8;
    assert!(((*CxxVector::element((&mut v).bind_lvalue(), (1_usize))) == (8)));
    (*CxxVector::element((&mut v).bind_lvalue(), (1_usize))) = 9;
    assert!(((*r) == (9)));
}
pub unsafe fn test_5() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let r: *const i32 = &(*CxxVector::element((&mut v).bind_lvalue(), (2_usize)));
    assert!(((*r) == (3)));
    (*CxxVector::element((&mut v).bind_lvalue(), (2_usize))) = 6;
    assert!(((*r) == (6)));
}
pub unsafe fn test_6() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut n: usize = CxxVector::size((&mut v).bind_lvalue_const());
    assert!(((n) == (3_usize)));
    n = 0_usize;
    n.prefix_dec();
    assert!(((n) > (CxxVector::size((&mut v).bind_lvalue_const()))));
}
pub unsafe fn test_7() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut d: isize = {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match (
            (temporary!(
                __tmp_1,
                (&raw mut __tmp_1).write(CxxVector::end((&mut v).bind_lvalue()))
            ) as *const RandomAccessIterator<i32>),
            (temporary!(
                __tmp_3,
                (&raw mut __tmp_3).write(CxxVector::begin((&mut v).bind_lvalue()))
            ) as *const RandomAccessIterator<i32>),
        ) {
            (__tmp_0, __tmp_2) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (__tmp_0).bind_lvalue_const(),
                    (__tmp_2).bind_lvalue_const(),
                );
                __r
            }
        }
    };
    assert!(((d) == (3_isize)));
    {
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        d = match (
            (temporary!(
                __tmp_5,
                (&raw mut __tmp_5).write(CxxVector::begin((&mut v).bind_lvalue()))
            ) as *const RandomAccessIterator<i32>),
            (temporary!(
                __tmp_7,
                (&raw mut __tmp_7).write(CxxVector::end((&mut v).bind_lvalue()))
            ) as *const RandomAccessIterator<i32>),
        ) {
            (__tmp_4, __tmp_6) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (__tmp_4).bind_lvalue_const(),
                    (__tmp_6).bind_lvalue_const(),
                );
                __r
            }
        }
    };
    assert!(((d) == (-3_i32 as isize)));
}
pub unsafe fn test_8() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it)
        .write(CxxVector::begin((&mut v).bind_lvalue())));
    (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32)) = 5;
    assert!(((*CxxVector::element((&mut v).bind_lvalue(), (0_usize))) == (5)));
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    assert!(
        ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32))
            == (2))
    );
    AdditionAssignment::addition_assignment(
        (&mut it).bind_lvalue(),
        (&(2_isize)).bind_lvalue_const(),
    )
    .as_ptr();
    {
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(
                    __tmp_8,
                    (&raw mut __tmp_8).write(CxxVector::end((&mut v).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
}
pub unsafe fn test_9() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it)
        .write(CxxVector::begin_const((&mut v).bind_lvalue_const())));
    assert!(
        ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *const i32))
            == (1))
    );
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    assert!(
        ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *const i32))
            == (2))
    );
    AdditionAssignment::addition_assignment(
        (&mut it).bind_lvalue(),
        (&(2_isize)).bind_lvalue_const(),
    )
    .as_ptr();
    {
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(
                    __tmp_9,
                    (&raw mut __tmp_9).write(CxxVector::end_const((&mut v).bind_lvalue_const()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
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
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
