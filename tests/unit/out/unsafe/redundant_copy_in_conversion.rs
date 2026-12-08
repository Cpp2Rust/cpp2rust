#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn sink_0(mut it: UnsafeBidirectionalIterator<(i32, i32)>) -> i32 {
    let mut cit: UnsafeBidirectionalIterator<(i32, i32)> =
        <UnsafeBidirectionalIterator<(i32, i32)>>::from((it).clone());
    return if Cpp17EqualityComparable::is_equal(
        (&mut cit).bind_lvalue_const(),
        (&mut { <UnsafeBidirectionalIterator<(i32, i32)>>::from((it).clone()) })
            .bind_lvalue_const(),
    ) {
        (*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()).1
    } else {
        0
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut m: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    {
        let mut __tmp_1: i32;
        (*{
            __tmp_1 = 0;
            &raw mut (*m.subscript_move(&mut __tmp_1, || 0_i32))
        }) = 1
    };
    let mut end: UnsafeBidirectionalIterator<(i32, i32)> = m.end();
    let mut it0: UnsafeBidirectionalIterator<(i32, i32)> = m.find(&0);
    let mut const_it: UnsafeBidirectionalIterator<(i32, i32)> =
        <UnsafeBidirectionalIterator<(i32, i32)>>::from((it0).clone());
    let mut r: i32 = if Cpp17EqualityComparable::is_equal(
        (&mut const_it).bind_lvalue_const(),
        (&mut { <UnsafeBidirectionalIterator<(i32, i32)>>::from((end).clone()) })
            .bind_lvalue_const(),
    ) {
        0
    } else {
        1
    };
    r += sink_0({
        let mut __v: UnsafeBidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor((&raw mut __v), (&mut it0).bind_lvalue_const());
        __v
    });
    r += if Cpp17EqualityComparable::is_equal(
        (&mut end).bind_lvalue_const(),
        (&mut end).bind_lvalue_const(),
    ) {
        0
    } else {
        1
    };
    assert!(((r) == (2)));
    object!(values, UnsafeCxxVector<u32>, |values| {
        Constructor::constructor(
            (values),
            (
                (&mut { UnsafeCxxInitializerList::new([7_u32, 8_u32, 9_u32]) })
                    .bind_parameter_object(),
            ),
        )
    });
    object!(middle, UnsafeRandomAccessIterator<u32>, |middle| {
        Addition::addition(
            (middle),
            (&mut { UnsafeCxxVector::begin((&mut values).bind_lvalue()) }).bind_lvalue_const(),
            (&1_isize).bind_lvalue_const(),
        )
    });
    let mut const_middle: UnsafeRandomAccessIterator<u32> =
        <UnsafeRandomAccessIterator<u32>>::from((middle).clone());
    assert!(
        ((*Indirection::indirection((&mut const_middle).bind_lvalue_const()).as_ptr()) == (8_u32))
    );
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut const_middle).bind_lvalue_const(),
        (&mut middle).bind_lvalue_const()
    ));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
