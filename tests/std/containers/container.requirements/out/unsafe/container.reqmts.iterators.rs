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
    object!(src, CxxVector<i32>, |src| {
        temporary!(__tmp_1: [ i32 ; 3] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        Constructor::constructor(
            (src),
            (({
                temporary!(
                    __tmp_0 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_1 = [1, 2, 3,]);
                            &mut __tmp_1
                        } as *const i32),
                        3
                    )
                );
                &mut __tmp_0
            })
            .bind_parameter_object(),),
        )
    });
    let mut it: RandomAccessIterator<i32> = CxxVector::begin((&mut src).bind_lvalue());
    object!(dst, CxxVector<i32>, |dst| {
        MoveConstructible::move_constructor((dst), (&mut src).bind_rvalue())
    });
    assert!(
        ((&mut (*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()) as *mut i32)
            == (&mut (*CxxVector::element((&mut dst).bind_lvalue(), 0_usize)) as *mut i32))
    );
    assert!(((*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()) == (1)));
}
pub unsafe fn test_1() {
    object!(src, CxxVector<i32>, |src| {
        temporary!(__tmp_3: [ i32 ; 3] );
        temporary!(__tmp_2: CxxInitializerList<i32> );
        Constructor::constructor(
            (src),
            (({
                temporary!(
                    __tmp_2 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_3 = [1, 2, 3,]);
                            &mut __tmp_3
                        } as *const i32),
                        3
                    )
                );
                &mut __tmp_2
            })
            .bind_parameter_object(),),
        )
    });
    object!(dst, CxxVector<i32>, |dst| {
        DefaultConstructible::default_constructor((dst))
    });
    let mut it: RandomAccessIterator<i32> = CxxVector::begin((&mut src).bind_lvalue());
    {
        MoveAssignable::move_assign((&mut dst).bind_lvalue().as_ptr(), (&mut src).bind_rvalue());
        &mut *(&mut dst).bind_lvalue().as_ptr()
    };
    assert!(
        ((&mut (*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()) as *mut i32)
            == (&mut (*CxxVector::element((&mut dst).bind_lvalue(), 0_usize)) as *mut i32))
    );
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    assert!(((*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()) == (2)));
}
pub unsafe fn test_2() {
    object!(a, CxxVector<i32>, |a| {
        temporary!(__tmp_5: [ i32 ; 2] );
        temporary!(__tmp_4: CxxInitializerList<i32> );
        Constructor::constructor(
            (a),
            (({
                temporary!(
                    __tmp_4 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_5 = [1, 2,]);
                            &mut __tmp_5
                        } as *const i32),
                        2
                    )
                );
                &mut __tmp_4
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<i32>, |b| {
        temporary!(__tmp_7: [ i32 ; 1] );
        temporary!(__tmp_6: CxxInitializerList<i32> );
        Constructor::constructor(
            (b),
            (({
                temporary!(
                    __tmp_6 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_7 = [3,]);
                            &mut __tmp_7
                        } as *const i32),
                        1
                    )
                );
                &mut __tmp_6
            })
            .bind_parameter_object(),),
        )
    });
    let mut it_a: RandomAccessIterator<i32> = CxxVector::begin((&mut a).bind_lvalue());
    let mut it_b: RandomAccessIterator<i32> = CxxVector::begin((&mut b).bind_lvalue());
    Swappable::swap((&mut a).bind_lvalue(), (&mut b).bind_lvalue());
    assert!(
        ((&mut (*Indirection::indirection((&mut it_a).bind_lvalue_const()).as_ptr()) as *mut i32)
            == (&mut (*CxxVector::element((&mut b).bind_lvalue(), 0_usize)) as *mut i32))
    );
    assert!(
        ((&mut (*Indirection::indirection((&mut it_b).bind_lvalue_const()).as_ptr()) as *mut i32)
            == (&mut (*CxxVector::element((&mut a).bind_lvalue(), 0_usize)) as *mut i32))
    );
    (*Indirection::indirection((&mut it_a).bind_lvalue_const()).as_ptr()) = 10;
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
