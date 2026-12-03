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
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MemberwiseUnsafe, Default,
)]
#[memberwise(move_constructor)]
pub struct p11_defaulted_move_constructor_is_trivial_MoveOnly {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p11_defaulted_move_constructor_is_trivial_MoveOnly {
    unsafe fn constructor(this: *mut Self, (mut value,): (i32,)) {
        (&raw mut (*this).value).write(value);
    }
}
impl ConvertibleToUnsafe<p11_defaulted_move_constructor_is_trivial_MoveOnly> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)>
    for p11_defaulted_move_constructor_is_trivial_MoveOnly
{
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p11_defaulted_move_constructor_is_trivial_MoveOnly as ConstructibleFromUnsafe<
                (i32,),
            >>::constructor(this, (copy_constructed_unsafe(src.as_const_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p11_defaulted_move_constructor_is_trivial_MoveOnly>
    for LvalueRefUnsafe<Const<i32>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)>
    for p11_defaulted_move_constructor_is_trivial_MoveOnly
{
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p11_defaulted_move_constructor_is_trivial_MoveOnly as ConstructibleFromUnsafe<
                (i32,),
            >>::constructor(this, (move_constructed_unsafe(src.as_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p11_defaulted_move_constructor_is_trivial_MoveOnly>
    for RvalueRefUnsafe<i32>
{
}
pub unsafe fn pass_0(
    mut object: p11_defaulted_move_constructor_is_trivial_MoveOnly,
) -> p11_defaulted_move_constructor_is_trivial_MoveOnly {
    return {
        let mut __v: p11_defaulted_move_constructor_is_trivial_MoveOnly =
            <p11_defaulted_move_constructor_is_trivial_MoveOnly>::zero_init();
        ConvertibleToUnsafe::convert(
            <RvalueRefUnsafe<p11_defaulted_move_constructor_is_trivial_MoveOnly>>::bind(
                &mut object,
            ),
            &raw mut __v,
        );
        __v
    };
}
pub unsafe fn test_1() {
    let mut result: p11_defaulted_move_constructor_is_trivial_MoveOnly = (unsafe {
        pass_0({
            let mut __v: p11_defaulted_move_constructor_is_trivial_MoveOnly =
                <p11_defaulted_move_constructor_is_trivial_MoveOnly>::zero_init();
            <p11_defaulted_move_constructor_is_trivial_MoveOnly as ConstructibleFromUnsafe<(
                i32,
            )>>::constructor(&raw mut __v, (7,));
            __v
        })
    });
    assert!(((result.value) == (7)));
}
pub unsafe fn read_by_value_2(mut it: UnsafeRandomAccessIterator<i32>) -> i32 {
    return (*it.iter_deref());
}
pub unsafe fn test_3() {
    let mut source: Vec<i32> = Vec::from([1, 2, 3]);
    let mut moved: Vec<i32> = source.clone();
    assert!(((moved.len()) == (3_usize)));
    assert!(((source.len()) == (3_usize)));
    let mut values: Vec<i32> = Vec::from([7, 8]);
    let mut it: UnsafeRandomAccessIterator<i32> = values.begin();
    assert!(((unsafe { read_by_value_2(it.clone(),) }) == (7)));
    assert!(((*it.iter_deref()) == (7)));
    let mut moved_it: UnsafeRandomAccessIterator<i32> = it.clone();
    assert!(((*moved_it.iter_deref()) == (7)));
    assert!(((*it.iter_deref()) == (7)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_1() });
    (unsafe { test_3() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
