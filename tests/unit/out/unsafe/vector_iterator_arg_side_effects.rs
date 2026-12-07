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
    let mut v: UnsafeCxxVector<i32> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut { UnsafeCxxInitializerList::new([1, 2, 3, 4]) }).bind_parameter_object(),),
        );
        __v
    };
    let mut it: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin((&mut v).bind_lvalue());
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    let mut r: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::erase(
        (&mut v).bind_lvalue(),
        <UnsafeRandomAccessIterator<i32>>::from({
            object!(__r, UnsafeRandomAccessIterator<i32>, |__this| {
                PostfixIncrement::postfix_increment(__this, (&mut it).bind_lvalue())
            });
            move_constructed(&raw mut __r)
        }),
    );
    assert!(((*Indirection::indirection((&mut r).bind_lvalue_const()).as_ptr()) == (3)));
    assert!(((UnsafeCxxVector::size((&mut v).bind_lvalue_const())) == (3_usize)));
    let mut it2: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin((&mut v).bind_lvalue());
    {
        r = {
            let mut __tmp_0: i32 = 9;
            UnsafeCxxVector::insert_rvalue(
                (&mut v).bind_lvalue(),
                <UnsafeRandomAccessIterator<i32>>::from({
                    object!(__r, UnsafeRandomAccessIterator<i32>, |__this| {
                        PostfixIncrement::postfix_increment(__this, (&mut it2).bind_lvalue())
                    });
                    move_constructed(&raw mut __r)
                }),
                (&mut __tmp_0).bind_rvalue(),
            )
        };
    };
    assert!(
        (((*Indirection::indirection((&mut r).bind_lvalue_const()).as_ptr()) == (9))
            && ((*UnsafeCxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (9)))
            && ((UnsafeCxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
    );
    let c: *const UnsafeCxxVector<i32> = &v;
    let mut i: i32 = 1;
    assert!(
        ((*UnsafeCxxVector::at_const(
            (c).bind_lvalue_const(),
            ({
                let mut __v: i32 = ZeroInitialization::zero_init();
                PostfixIncrement::postfix_increment(&raw mut __v, (&mut i).bind_lvalue());
                __v
            } as usize)
        )) == (1))
            && ((i) == (2))
    );
    let mut w: UnsafeCxxVector<i32> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut { UnsafeCxxInitializerList::new([10, 20, 30, 40]) }).bind_parameter_object(),),
        );
        __v
    };
    let mut a: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::end((&mut w).bind_lvalue());
    let ra: *mut UnsafeRandomAccessIterator<i32> =
        &mut (*SubtractionAssignment::subtraction_assignment(
            (&mut a).bind_lvalue(),
            (&3_isize).bind_lvalue_const(),
        )
        .as_ptr());
    assert!(
        ((ra) == (&mut a as *mut UnsafeRandomAccessIterator<i32>))
            && ((*Indirection::indirection((&mut a).bind_lvalue_const()).as_ptr()) == (20))
    );
    let rb: *mut UnsafeRandomAccessIterator<i32> =
        &mut (*PrefixIncrement::prefix_increment((&mut a).bind_lvalue()).as_ptr());
    assert!(
        ((rb) == (&mut a as *mut UnsafeRandomAccessIterator<i32>))
            && ((*Indirection::indirection((&mut a).bind_lvalue_const()).as_ptr()) == (30))
    );
    let rc: *mut UnsafeRandomAccessIterator<i32> =
        &mut (*PrefixDecrement::prefix_decrement((&mut a).bind_lvalue()).as_ptr());
    assert!(
        ((rc) == (&mut a as *mut UnsafeRandomAccessIterator<i32>))
            && ((*Indirection::indirection((&mut a).bind_lvalue_const()).as_ptr()) == (20))
    );
    let rd: *mut UnsafeRandomAccessIterator<i32> = &mut (*AdditionAssignment::addition_assignment(
        (&mut a).bind_lvalue(),
        (&2_isize).bind_lvalue_const(),
    )
    .as_ptr());
    assert!(
        ((rd) == (&mut a as *mut UnsafeRandomAccessIterator<i32>))
            && ((*Indirection::indirection((&mut a).bind_lvalue_const()).as_ptr()) == (40))
    );
    let mut b: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin((&mut w).bind_lvalue());
    let mut x: i32 = (*Indirection::indirection(
        (PrefixIncrement::prefix_increment((&mut b).bind_lvalue()).as_ptr()).bind_lvalue_const(),
    )
    .as_ptr());
    assert!(((x) == (20)));
    let mut k: UnsafeRandomAccessIterator<i32> =
        (*PrefixIncrement::prefix_increment((&mut b).bind_lvalue()).as_ptr()).clone();
    PrefixIncrement::prefix_increment((&mut k).bind_lvalue()).as_ptr();
    assert!(
        ((*Indirection::indirection((&mut k).bind_lvalue_const()).as_ptr()) == (40))
            && ((*Indirection::indirection((&mut b).bind_lvalue_const()).as_ptr()) == (30))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
