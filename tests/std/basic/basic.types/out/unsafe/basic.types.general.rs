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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_pointer_to_data_member_bytes_round_trip_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible for p2_pointer_to_data_member_bytes_round_trip_HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for p2_pointer_to_data_member_bytes_round_trip_HasTwoInts {
    type Type = TrueType;
}
pub unsafe fn test_0() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p2_pointer_to_data_member_bytes_round_trip_HasTwoInts,
        second
    ) as isize);
    let mut bytes: [u8; 8] = [0_u8; 8];
    {
        let mut __tmp_0 = { (bytes.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_1 = { ((&mut pm as *mut DataMemberPointer) as *const ::libc::c_void) };
        if ::std::mem::size_of::<DataMemberPointer>() != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_1,
                __tmp_0,
                ::std::mem::size_of::<DataMemberPointer>(),
            )
        }
        __tmp_0
    };
    pm = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p2_pointer_to_data_member_bytes_round_trip_HasTwoInts,
        first
    ) as isize);
    {
        let mut __tmp_2 = { ((&mut pm as *mut DataMemberPointer) as *mut ::libc::c_void) };
        let mut __tmp_3 = { (bytes.as_mut_ptr() as *const ::libc::c_void) };
        if ::std::mem::size_of::<DataMemberPointer>() != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_3,
                __tmp_2,
                ::std::mem::size_of::<DataMemberPointer>(),
            )
        }
        __tmp_2
    };
    assert!(
        ((pm)
            == (DataMemberPointer::from_offset(::std::mem::offset_of!(
                p2_pointer_to_data_member_bytes_round_trip_HasTwoInts,
                second
            ) as isize)))
    );
    let mut obj: p2_pointer_to_data_member_bytes_round_trip_HasTwoInts =
        p2_pointer_to_data_member_bytes_round_trip_HasTwoInts {
            first: 3,
            second: 4,
        };
    assert!(
        ((*(&mut obj as *mut p2_pointer_to_data_member_bytes_round_trip_HasTwoInts)
            .wrapping_byte_offset((pm).offset())
            .cast::<i32>())
            == (4))
    );
    let mut null_pm: DataMemberPointer = DataMemberPointer::null();
    {
        let mut __tmp_4 = { (bytes.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_5 = { ((&mut null_pm as *mut DataMemberPointer) as *const ::libc::c_void) };
        if ::std::mem::size_of::<DataMemberPointer>() != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_5,
                __tmp_4,
                ::std::mem::size_of::<DataMemberPointer>(),
            )
        }
        __tmp_4
    };
    null_pm = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p2_pointer_to_data_member_bytes_round_trip_HasTwoInts,
        first
    ) as isize);
    {
        let mut __tmp_6 = { ((&mut null_pm as *mut DataMemberPointer) as *mut ::libc::c_void) };
        let mut __tmp_7 = { (bytes.as_mut_ptr() as *const ::libc::c_void) };
        if ::std::mem::size_of::<DataMemberPointer>() != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_7,
                __tmp_6,
                ::std::mem::size_of::<DataMemberPointer>(),
            )
        }
        __tmp_6
    };
    assert!((null_pm).is_null());
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_pointer_to_data_member_bytes_copied_to_other_object_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible
    for p3_pointer_to_data_member_bytes_copied_to_other_object_HasTwoInts
{
    type Type = TrueType;
}
impl IsCopyConstructible for p3_pointer_to_data_member_bytes_copied_to_other_object_HasTwoInts {
    type Type = TrueType;
}
pub unsafe fn test_1() {
    let mut source: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p3_pointer_to_data_member_bytes_copied_to_other_object_HasTwoInts,
        second
    ) as isize);
    let mut destination: DataMemberPointer =
        DataMemberPointer::from_offset(::std::mem::offset_of!(
            p3_pointer_to_data_member_bytes_copied_to_other_object_HasTwoInts,
            first
        ) as isize);
    {
        let mut __tmp_8 = { ((&mut destination as *mut DataMemberPointer) as *mut ::libc::c_void) };
        let mut __tmp_9 = { ((&mut source as *mut DataMemberPointer) as *const ::libc::c_void) };
        if ::std::mem::size_of::<DataMemberPointer>() != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_9,
                __tmp_8,
                ::std::mem::size_of::<DataMemberPointer>(),
            )
        }
        __tmp_8
    };
    assert!(((destination) == (source)));
    let mut obj: p3_pointer_to_data_member_bytes_copied_to_other_object_HasTwoInts =
        p3_pointer_to_data_member_bytes_copied_to_other_object_HasTwoInts {
            first: 3,
            second: 4,
        };
    assert!(
        ((*(&mut obj as *mut p3_pointer_to_data_member_bytes_copied_to_other_object_HasTwoInts)
            .wrapping_byte_offset((destination).offset())
            .cast::<i32>())
            == (4))
    );
    let mut null_source: DataMemberPointer = DataMemberPointer::null();
    {
        let mut __tmp_10 =
            { ((&mut destination as *mut DataMemberPointer) as *mut ::libc::c_void) };
        let mut __tmp_11 =
            { ((&mut null_source as *mut DataMemberPointer) as *const ::libc::c_void) };
        if ::std::mem::size_of::<DataMemberPointer>() != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_11,
                __tmp_10,
                ::std::mem::size_of::<DataMemberPointer>(),
            )
        }
        __tmp_10
    };
    assert!((destination).is_null());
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
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
