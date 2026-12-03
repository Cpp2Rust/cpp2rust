extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter {
    pub amount: i32,
}
impl p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter {
    pub unsafe fn add(this: *const Self, mut amount: i32) -> i32 {
        return (((*this).amount) + (amount));
    }
}
impl ConstructibleFromUnsafe<(i32,)>
    for p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter
{
    unsafe fn constructor(this: *mut Self, (mut amount,): (i32,)) {
        (&raw mut (*this).amount).write(((amount) + (1)));
        amount += 10;
        assert!(((amount) == (14)));
        assert!((((*this).amount) == (5)));
    }
}
impl ConvertibleToUnsafe<p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter>
    for i32
{
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)>
    for p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter
{
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter as ConstructibleFromUnsafe<(i32 ,)>>::constructor(this, (copy_constructed_unsafe(src.as_const_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter>
    for LvalueRefUnsafe<Const<i32>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)>
    for p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter
{
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter as ConstructibleFromUnsafe<(i32 ,)>>::constructor(this, (move_constructed_unsafe(src.as_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter>
    for RvalueRefUnsafe<i32>
{
}
pub unsafe fn test_0() {
    object_unsafe!(
        object,
        p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter,
        (i32,),
        (4,)
    );
    assert!(((object.amount) == (5)));
    assert!(
        ((unsafe {
            p1_1_parameter_hides_member_in_constructor_HasMemberNamedLikeParameter::add(
                &raw const object,
                20,
            )
        }) == (25))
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
    assert!(((unsafe { scale_2(5,) }) == (10)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut rate_1)) == (3)));
    assert!(((unsafe { read_rate_3() }) == (3)));
}
pub unsafe fn test_5() {
    let mut amount: i32 = 6;
    let mut total: i32 = 0;
    let mut add_doubled: FnPtr<fn(i32) -> i32> = lambda_unsafe!(
        {
            let total: *mut i32 = &mut total;
        },
        |mut amount: i32| -> i32 {
            amount *= 2;
            (*total) += amount;
            return amount;
        }
    );
    assert!(((unsafe { add_doubled.call(4,) }) == (8)));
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
    (unsafe { test_0() });
    (unsafe { test_4() });
    (unsafe { test_5() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const rate_1);
}
