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
    object!(src, (CxxVector<i32>), |src| Constructor::construct(
        (src),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut it: RandomAccessIterator<i32> = (src).begin();
    object!(dst, (CxxVector<i32>), |dst| Constructor::construct(
        (dst),
        ((&mut src).bind_rvalue(),)
    ));
    assert!(
        ((&mut (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32))
            as *mut i32)
            == (&mut (*(dst).element((0_usize))) as *mut i32))
    );
    assert!(
        ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32))
            == (1))
    );
}
pub unsafe fn test_1() {
    object!(src, (CxxVector<i32>), |src| Constructor::construct(
        (src),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(dst, (CxxVector<i32>), |dst| Constructor::construct(
        (dst),
        ()
    ));
    let mut it: RandomAccessIterator<i32> = (src).begin();
    MoveAssignable::move_assign((&mut dst).bind_lvalue(), (&mut src).bind_rvalue()).as_ptr();
    assert!(
        ((&mut (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32))
            as *mut i32)
            == (&mut (*(dst).element((0_usize))) as *mut i32))
    );
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    assert!(
        ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32))
            == (2))
    );
}
pub unsafe fn test_2() {
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b),
        (
            (&mut (CxxInitializerList::new((&mut ([3,]) as *const i32), 1)))
                .bind_parameter_object(),
        )
    ));
    let mut it_a: RandomAccessIterator<i32> = (a).begin();
    let mut it_b: RandomAccessIterator<i32> = (b).begin();
    Swappable::swap((&mut a).bind_lvalue(), (&mut b).bind_lvalue());
    assert!(
        ((&mut (*((Indirection::indirection((&mut it_a).bind_lvalue_const())).as_ptr() as *mut i32))
            as *mut i32)
            == (&mut (*(b).element((0_usize))) as *mut i32))
    );
    assert!(
        ((&mut (*((Indirection::indirection((&mut it_b).bind_lvalue_const())).as_ptr() as *mut i32))
            as *mut i32)
            == (&mut (*(a).element((0_usize))) as *mut i32))
    );
    (*((Indirection::indirection((&mut it_a).bind_lvalue_const())).as_ptr() as *mut i32)) = 10;
    assert!(((*(b).element((0_usize))) == (10)));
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
