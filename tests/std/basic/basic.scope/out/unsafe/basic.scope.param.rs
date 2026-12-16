#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter {
    pub amount: i32,
}
impl p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter {
    pub unsafe fn constructor_1(this: *mut Self, mut amount: i32) {
        (&raw mut (*this).amount).write(((amount) + (1)));
        amount += 10;
        assert!(((amount) == (14)));
        assert!((((*this).amount) == (5)));
    }
    pub unsafe fn add(
        this: LvalueRef<
            Const<p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter>,
        >,
        mut amount: i32,
    ) -> i32 {
        let this = (this.as_ptr()
            as *const p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter);
        return (((*this).amount) + (amount));
    }
}
pub unsafe fn test_0() {
    object!(
        object,
        p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter::constructor_1(4)
    );
    assert!(((object.amount) == (5)));
    assert!(
        ((p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter::add(
            LvalueRef::bind(&raw const object),
            20,
        )) == (25))
    );
    assert!(((object.amount) == (5)));
}
pub static mut rate_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
pub unsafe fn scale_2(mut rate: i32) -> i32 {
    rate *= 2;
    return rate;
}
pub unsafe fn read_rate_3() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut rate_1));
}
pub unsafe fn test_4() {
    assert!(((scale_2(5,)) == (10)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut rate_1)) == (3)));
    assert!(((read_rate_3()) == (3)));
}
pub unsafe fn test_5() {
    let mut amount: i32 = 6;
    let mut total: i32 = 0;
    let mut add_doubled: FnPtr<fn(i32) -> i32> = lambda!(
        {
            let total: *mut i32 = &mut total;
        },
        |mut amount: i32| -> i32 {
            amount *= 2;
            (*total) += amount;
            return amount;
        }
    );
    assert!(((add_doubled.call(4,)) == (8)));
    assert!(((total) == (8)));
    assert!(((amount) == (6)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_4();
    test_5();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const rate_1);
}
