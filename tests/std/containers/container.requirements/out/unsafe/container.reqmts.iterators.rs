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
    object!(src, (CxxVector<i32>), |src| Constructor::constructor(
        (src),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it)
        .write(CxxVector::begin((&mut src).bind_lvalue())));
    object!(dst, (CxxVector<i32>), |dst| {
        MoveConstructible::move_constructor((dst), (&mut src).bind_rvalue())
    });
    assert!(
        ((&mut (*(({
            let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut it).bind_lvalue_const());
            __r
        })
        .as_ptr() as *mut i32)) as *mut i32)
            == (&mut (*CxxVector::element((&mut dst).bind_lvalue(), 0_usize)) as *mut i32))
    );
    assert!(
        ((*(({
            let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut it).bind_lvalue_const());
            __r
        })
        .as_ptr() as *mut i32))
            == (1))
    );
}
pub unsafe fn test_1() {
    object!(src, (CxxVector<i32>), |src| Constructor::constructor(
        (src),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(dst, (CxxVector<i32>), |dst| {
        DefaultConstructible::default_constructor((dst))
    });
    object!(it, (RandomAccessIterator<i32>), |it| (it)
        .write(CxxVector::begin((&mut src).bind_lvalue())));
    {
        MoveAssignable::move_assign((&mut dst).bind_lvalue().as_ptr(), (&mut src).bind_rvalue());
        &mut *(&mut dst).bind_lvalue().as_ptr()
    };
    assert!(
        ((&mut (*(({
            let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut it).bind_lvalue_const());
            __r
        })
        .as_ptr() as *mut i32)) as *mut i32)
            == (&mut (*CxxVector::element((&mut dst).bind_lvalue(), 0_usize)) as *mut i32))
    );
    {
        let mut __r: <RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult =
            ZeroInitialization::zero_init();
        PrefixIncrement::prefix_increment(&raw mut __r, (&mut it).bind_lvalue());
        __r.as_ptr()
    };
    assert!(
        ((*(({
            let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut it).bind_lvalue_const());
            __r
        })
        .as_ptr() as *mut i32))
            == (2))
    );
}
pub unsafe fn test_2() {
    object!(a, (CxxVector<i32>), |a| Constructor::constructor(
        (a),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::constructor(
        (b),
        (
            (&mut (CxxInitializerList::new((&mut ([3,]) as *const i32), 1)))
                .bind_parameter_object(),
        )
    ));
    object!(it_a, (RandomAccessIterator<i32>), |it_a| (it_a)
        .write(CxxVector::begin((&mut a).bind_lvalue())));
    object!(it_b, (RandomAccessIterator<i32>), |it_b| (it_b)
        .write(CxxVector::begin((&mut b).bind_lvalue())));
    Swappable::swap((&mut a).bind_lvalue(), (&mut b).bind_lvalue());
    assert!(
        ((&mut (*(({
            let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut it_a).bind_lvalue_const());
            __r
        })
        .as_ptr() as *mut i32)) as *mut i32)
            == (&mut (*CxxVector::element((&mut b).bind_lvalue(), 0_usize)) as *mut i32))
    );
    assert!(
        ((&mut (*(({
            let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut it_b).bind_lvalue_const());
            __r
        })
        .as_ptr() as *mut i32)) as *mut i32)
            == (&mut (*CxxVector::element((&mut a).bind_lvalue(), 0_usize)) as *mut i32))
    );
    (*(({
        let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
            ZeroInitialization::zero_init();
        Indirection::indirection(&raw mut __r, (&mut it_a).bind_lvalue_const());
        __r
    })
    .as_ptr() as *mut i32)) = 10;
    assert!(((*CxxVector::element((&mut b).bind_lvalue(), 0_usize)) == (10)));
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
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
