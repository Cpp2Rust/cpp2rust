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
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_1: [ i32 ; 4] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        Constructor::constructor(
            (v),
            (({
                temporary!(
                    __tmp_0 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_1 = [1, 2, 3, 4,]);
                            &mut __tmp_1
                        } as *const i32),
                        4
                    )
                );
                &mut __tmp_0
            })
            .bind_parameter_object(),),
        )
    });
    let mut it: RandomAccessIterator<i32> = CxxVector::begin((&mut v).bind_lvalue());
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    let mut r: RandomAccessIterator<i32> = {
        temporary!(__tmp_2: RandomAccessIterator<i32>  = ZeroInitialization::zero_init());
        CxxVector::erase((&mut v).bind_lvalue(), {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            CopyConstructible::copy_constructor(
                (&raw mut __v),
                ({
                    temporary!(
                        __tmp_2,
                        PostfixIncrement::postfix_increment(
                            (&raw mut __tmp_2),
                            (&mut it).bind_lvalue()
                        )
                    );
                    &mut __tmp_2
                })
                .bind_lvalue_const(),
            );
            __v
        })
    };
    assert!(((*Indirection::indirection((&mut r).bind_lvalue_const()).as_ptr()) == (3)));
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize)));
    let mut it2: RandomAccessIterator<i32> = CxxVector::begin((&mut v).bind_lvalue());
    {
        temporary!(__tmp_4: RandomAccessIterator<i32>  = ZeroInitialization::zero_init());
        temporary!(__tmp_5: i32 );
        temporary!(__tmp_3: RandomAccessIterator<i32> );
        &mut *MoveAssignable::move_assign(
            (&mut r).bind_lvalue().as_ptr(),
            ({
                temporary!(
                    __tmp_3 = CxxVector::insert_rvalue(
                        (&mut v).bind_lvalue(),
                        {
                            let mut __v: RandomAccessIterator<i32> =
                                ZeroInitialization::zero_init();
                            CopyConstructible::copy_constructor(
                                (&raw mut __v),
                                ({
                                    temporary!(
                                        __tmp_4,
                                        PostfixIncrement::postfix_increment(
                                            (&raw mut __tmp_4),
                                            (&mut it2).bind_lvalue()
                                        )
                                    );
                                    &mut __tmp_4
                                })
                                .bind_lvalue_const(),
                            );
                            __v
                        },
                        ({
                            temporary!(__tmp_5 = 9);
                            &mut __tmp_5
                        })
                        .bind_rvalue()
                    )
                );
                &mut __tmp_3
            })
            .bind_rvalue(),
        )
    };
    assert!(
        (((*Indirection::indirection((&mut r).bind_lvalue_const()).as_ptr()) == (9))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (9)))
            && ((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
    );
    let c: *const CxxVector<i32> = &v;
    let mut i: i32 = 1;
    assert!(
        ((*CxxVector::at_const((c).bind_lvalue_const(), (i.postfix_inc() as usize))) == (1))
            && ((i) == (2))
    );
    object!(w, CxxVector<i32>, |w| {
        temporary!(__tmp_7: [ i32 ; 4] );
        temporary!(__tmp_6: CxxInitializerList<i32> );
        Constructor::constructor(
            (w),
            (({
                temporary!(
                    __tmp_6 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_7 = [10, 20, 30, 40,]);
                            &mut __tmp_7
                        } as *const i32),
                        4
                    )
                );
                &mut __tmp_6
            })
            .bind_parameter_object(),),
        )
    });
    let mut a: RandomAccessIterator<i32> = CxxVector::end((&mut w).bind_lvalue());
    let ra: *mut RandomAccessIterator<i32> = &mut (*SubtractionAssignment::subtraction_assignment(
        (&mut a).bind_lvalue(),
        (&3_isize).bind_lvalue_const(),
    )
    .as_ptr());
    assert!(
        ((ra) == (&mut a as *mut RandomAccessIterator<i32>))
            && ((*Indirection::indirection((&mut a).bind_lvalue_const()).as_ptr()) == (20))
    );
    let rb: *mut RandomAccessIterator<i32> =
        &mut (*PrefixIncrement::prefix_increment((&mut a).bind_lvalue()).as_ptr());
    assert!(
        ((rb) == (&mut a as *mut RandomAccessIterator<i32>))
            && ((*Indirection::indirection((&mut a).bind_lvalue_const()).as_ptr()) == (30))
    );
    let rc: *mut RandomAccessIterator<i32> =
        &mut (*PrefixDecrement::prefix_decrement((&mut a).bind_lvalue()).as_ptr());
    assert!(
        ((rc) == (&mut a as *mut RandomAccessIterator<i32>))
            && ((*Indirection::indirection((&mut a).bind_lvalue_const()).as_ptr()) == (20))
    );
    let rd: *mut RandomAccessIterator<i32> = &mut (*AdditionAssignment::addition_assignment(
        (&mut a).bind_lvalue(),
        (&2_isize).bind_lvalue_const(),
    )
    .as_ptr());
    assert!(
        ((rd) == (&mut a as *mut RandomAccessIterator<i32>))
            && ((*Indirection::indirection((&mut a).bind_lvalue_const()).as_ptr()) == (40))
    );
    let mut b: RandomAccessIterator<i32> = CxxVector::begin((&mut w).bind_lvalue());
    let mut x: i32 = (*Indirection::indirection(
        (PrefixIncrement::prefix_increment((&mut b).bind_lvalue()).as_ptr()).bind_lvalue_const(),
    )
    .as_ptr());
    assert!(((x) == (20)));
    object!(k, RandomAccessIterator<i32>, |k| {
        CopyConstructible::copy_constructor(
            (k),
            (PrefixIncrement::prefix_increment((&mut b).bind_lvalue()).as_ptr())
                .bind_lvalue_const(),
        )
    });
    PrefixIncrement::prefix_increment((&mut k).bind_lvalue()).as_ptr();
    assert!(
        ((*Indirection::indirection((&mut k).bind_lvalue_const()).as_ptr()) == (40))
            && ((*Indirection::indirection((&mut b).bind_lvalue_const()).as_ptr()) == (30))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
