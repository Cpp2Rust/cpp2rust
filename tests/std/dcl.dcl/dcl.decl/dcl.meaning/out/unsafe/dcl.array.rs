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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_array_of_pointers_to_data_members_HasThreeInts {
    pub first: i32,
    pub second: i32,
    pub third: i32,
}
pub unsafe fn test_0() {
    let mut members: [DataMemberPointer; 3] = [
        DataMemberPointer::from_offset(::std::mem::offset_of!(
            p6_array_of_pointers_to_data_members_HasThreeInts,
            third
        ) as isize),
        DataMemberPointer::from_offset(::std::mem::offset_of!(
            p6_array_of_pointers_to_data_members_HasThreeInts,
            first
        ) as isize),
        DataMemberPointer::from_offset(::std::mem::offset_of!(
            p6_array_of_pointers_to_data_members_HasThreeInts,
            second
        ) as isize),
    ];
    let mut obj: p6_array_of_pointers_to_data_members_HasThreeInts =
        p6_array_of_pointers_to_data_members_HasThreeInts {
            first: 4,
            second: 5,
            third: 6,
        };
    assert!(
        (({
            (*(&mut obj as *mut p6_array_of_pointers_to_data_members_HasThreeInts)
                .wrapping_byte_offset(({ members[(0) as usize] }).offset())
                .cast::<i32>())
        }) == (6))
    );
    assert!(
        (({
            (*(&mut obj as *mut p6_array_of_pointers_to_data_members_HasThreeInts)
                .wrapping_byte_offset(({ members[(1) as usize] }).offset())
                .cast::<i32>())
        }) == (4))
    );
    assert!(
        (({
            (*(&mut obj as *mut p6_array_of_pointers_to_data_members_HasThreeInts)
                .wrapping_byte_offset(({ members[(2) as usize] }).offset())
                .cast::<i32>())
        }) == (5))
    );
    let mut element: *mut DataMemberPointer = members.as_mut_ptr();
    assert!(
        (({ element }.offset((1) as isize))
            == (&mut members[(1) as usize] as *mut DataMemberPointer))
    );
    assert!(
        (({
            (*(&mut obj as *mut p6_array_of_pointers_to_data_members_HasThreeInts)
                .wrapping_byte_offset(({ (*{ element }.offset((1) as isize)) }).offset())
                .cast::<i32>())
        }) == (4))
    );
    element.prefix_inc();
    element.prefix_inc();
    assert!((({ element }) == (&mut members[(2) as usize] as *mut DataMemberPointer)));
    assert!(
        (({
            (*(&mut obj as *mut p6_array_of_pointers_to_data_members_HasThreeInts)
                .wrapping_byte_offset(({ (*{ element }) }).offset())
                .cast::<i32>())
        }) == (5))
    );
    members[(2) as usize] = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p6_array_of_pointers_to_data_members_HasThreeInts,
        third
    ) as isize);
    assert!(
        (({
            (*(&mut obj as *mut p6_array_of_pointers_to_data_members_HasThreeInts)
                .wrapping_byte_offset(({ (*{ element }) }).offset())
                .cast::<i32>())
        }) == (6))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
