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
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4,]) as *const i32), 4)))
                .bind_parameter_object(),
        )
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it)
        .write(CxxVector::begin((&raw mut v).bind_lvalue())));
    PrefixIncrement::prefix_increment((&raw mut it).bind_lvalue()).as_ptr();
    object!(r, (RandomAccessIterator<i32>), |r| {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        (r).write(CxxVector::erase(
            (&raw mut v).bind_lvalue(),
            (temporary!(
                __tmp_0,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_0),
                    (temporary!(
                        __tmp_1,
                        PostfixIncrement::postfix_increment(
                            (&raw mut __tmp_1),
                            (&raw mut it).bind_lvalue()
                        )
                    ))
                    .bind_lvalue_const()
                )
            ))
            .bind_parameter_object(),
        ))
    });
    assert!(((*Indirection::indirection((&raw mut r).bind_lvalue_const()).as_ptr()) == (3)));
    assert!(((CxxVector::size((&raw mut v).bind_lvalue_const())) == (3_usize)));
    object!(it2, (RandomAccessIterator<i32>), |it2| (it2)
        .write(CxxVector::begin((&raw mut v).bind_lvalue())));
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        &mut *MoveAssignable::move_assign(
            (&raw mut r).bind_lvalue().as_ptr(),
            (temporary!(
                __tmp_2,
                (&raw mut __tmp_2).write(CxxVector::insert_rvalue(
                    (&raw mut v).bind_lvalue(),
                    (temporary!(
                        __tmp_3,
                        CopyConstructible::copy_constructor(
                            (&raw mut __tmp_3),
                            (temporary!(
                                __tmp_4,
                                PostfixIncrement::postfix_increment(
                                    (&raw mut __tmp_4),
                                    (&raw mut it2).bind_lvalue()
                                )
                            ))
                            .bind_lvalue_const()
                        )
                    ))
                    .bind_parameter_object(),
                    (&mut (9)).bind_rvalue()
                ))
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        (((*Indirection::indirection((&raw mut r).bind_lvalue_const()).as_ptr()) == (9))
            && ((*CxxVector::element((&raw mut v).bind_lvalue(), 0_usize)) == (9)))
            && ((CxxVector::size((&raw mut v).bind_lvalue_const())) == (4_usize))
    );
    let c: *const CxxVector<i32> = &raw const v;
    let mut i: i32 = 1;
    assert!(
        ((*CxxVector::at_const((c).bind_lvalue_const(), (i.postfix_inc() as usize))) == (1))
            && ((i) == (2))
    );
    object!(w, (CxxVector<i32>), |w| Constructor::constructor(
        (w),
        (
            (&mut (CxxInitializerList::new((&mut ([10, 20, 30, 40,]) as *const i32), 4)))
                .bind_parameter_object(),
        )
    ));
    object!(a, (RandomAccessIterator<i32>), |a| (a)
        .write(CxxVector::end((&raw mut w).bind_lvalue())));
    let ra: *mut RandomAccessIterator<i32> =
        &raw mut (*SubtractionAssignment::subtraction_assignment(
            (&raw mut a).bind_lvalue(),
            (&raw const 3_isize).bind_lvalue_const(),
        )
        .as_ptr());
    assert!(
        ((ra) == (&raw mut a as *mut RandomAccessIterator<i32>))
            && ((*Indirection::indirection((&raw mut a).bind_lvalue_const()).as_ptr()) == (20))
    );
    let rb: *mut RandomAccessIterator<i32> =
        &raw mut (*PrefixIncrement::prefix_increment((&raw mut a).bind_lvalue()).as_ptr());
    assert!(
        ((rb) == (&raw mut a as *mut RandomAccessIterator<i32>))
            && ((*Indirection::indirection((&raw mut a).bind_lvalue_const()).as_ptr()) == (30))
    );
    let rc: *mut RandomAccessIterator<i32> =
        &raw mut (*PrefixDecrement::prefix_decrement((&raw mut a).bind_lvalue()).as_ptr());
    assert!(
        ((rc) == (&raw mut a as *mut RandomAccessIterator<i32>))
            && ((*Indirection::indirection((&raw mut a).bind_lvalue_const()).as_ptr()) == (20))
    );
    let rd: *mut RandomAccessIterator<i32> = &raw mut (*AdditionAssignment::addition_assignment(
        (&raw mut a).bind_lvalue(),
        (&raw const 2_isize).bind_lvalue_const(),
    )
    .as_ptr());
    assert!(
        ((rd) == (&raw mut a as *mut RandomAccessIterator<i32>))
            && ((*Indirection::indirection((&raw mut a).bind_lvalue_const()).as_ptr()) == (40))
    );
    object!(b, (RandomAccessIterator<i32>), |b| (b)
        .write(CxxVector::begin((&raw mut w).bind_lvalue())));
    let mut x: i32 = (*Indirection::indirection(
        (PrefixIncrement::prefix_increment((&raw mut b).bind_lvalue()).as_ptr())
            .bind_lvalue_const(),
    )
    .as_ptr());
    assert!(((x) == (20)));
    object!(k, (RandomAccessIterator<i32>), |k| {
        CopyConstructible::copy_constructor(
            (k),
            (PrefixIncrement::prefix_increment((&raw mut b).bind_lvalue()).as_ptr())
                .bind_lvalue_const(),
        )
    });
    PrefixIncrement::prefix_increment((&raw mut k).bind_lvalue()).as_ptr();
    assert!(
        ((*Indirection::indirection((&raw mut k).bind_lvalue_const()).as_ptr()) == (40))
            && ((*Indirection::indirection((&raw mut b).bind_lvalue_const()).as_ptr()) == (30))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
