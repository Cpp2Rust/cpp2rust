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
pub struct p2_pointer_to_array_member_HasIntArray {
    pub before: i32,
    pub elements: [i32; 3],
}
impl IsNothrowMoveConstructible for p2_pointer_to_array_member_HasIntArray {
    type Type = TrueType;
}
impl IsCopyConstructible for p2_pointer_to_array_member_HasIntArray {
    type Type = TrueType;
}
pub unsafe fn test_0() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p2_pointer_to_array_member_HasIntArray,
        elements
    ) as isize);
    let mut obj: p2_pointer_to_array_member_HasIntArray = p2_pointer_to_array_member_HasIntArray {
        before: 1,
        elements: [2, 3, 4],
    };
    assert!(
        (((*(&mut obj as *mut p2_pointer_to_array_member_HasIntArray)
            .wrapping_byte_offset((pm).offset())
            .cast::<[i32; 3]>())[(0) as usize])
            == (2))
    );
    assert!(
        (((*(&mut obj as *mut p2_pointer_to_array_member_HasIntArray)
            .wrapping_byte_offset((pm).offset())
            .cast::<[i32; 3]>())[(2) as usize])
            == (4))
    );
    (*(&mut obj as *mut p2_pointer_to_array_member_HasIntArray)
        .wrapping_byte_offset((pm).offset())
        .cast::<[i32; 3]>())[(1) as usize] = 7;
    assert!(((obj.elements[(1) as usize]) == (7)));
    assert!(((obj.before) == (1)));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_pointer_to_data_member_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible for p2_pointer_to_data_member_HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for p2_pointer_to_data_member_HasTwoInts {
    type Type = TrueType;
}
pub unsafe fn test_1() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p2_pointer_to_data_member_HasTwoInts,
        first
    ) as isize);
    let mut obj: p2_pointer_to_data_member_HasTwoInts = p2_pointer_to_data_member_HasTwoInts {
        first: 3,
        second: 4,
    };
    assert!(
        ((*(&mut obj as *mut p2_pointer_to_data_member_HasTwoInts)
            .wrapping_byte_offset((pm).offset())
            .cast::<i32>())
            == (3))
    );
    (*(&mut obj as *mut p2_pointer_to_data_member_HasTwoInts)
        .wrapping_byte_offset((pm).offset())
        .cast::<i32>()) = 5;
    assert!(((obj.first) == (5)));
    assert!(((obj.second) == (4)));
    pm = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p2_pointer_to_data_member_HasTwoInts,
        second
    ) as isize);
    assert!(
        ((*(&mut obj as *mut p2_pointer_to_data_member_HasTwoInts)
            .wrapping_byte_offset((pm).offset())
            .cast::<i32>())
            == (4))
    );
    (*(&mut obj as *mut p2_pointer_to_data_member_HasTwoInts)
        .wrapping_byte_offset((pm).offset())
        .cast::<i32>()) = 6;
    assert!(((obj.first) == (5)));
    assert!(((obj.second) == (6)));
}
pub static mut pm_2: std::cell::LazyCell<DataMemberPointer> =
    std::cell::LazyCell::new(|| unsafe { DataMemberPointer::null() });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_pointer_to_member_of_incomplete_class_CompletedLater {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible for p2_pointer_to_member_of_incomplete_class_CompletedLater {
    type Type = TrueType;
}
impl IsCopyConstructible for p2_pointer_to_member_of_incomplete_class_CompletedLater {
    type Type = TrueType;
}
pub unsafe fn test_3() {
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut pm_2)).is_null());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut pm_2)) =
        DataMemberPointer::from_offset(::std::mem::offset_of!(
            p2_pointer_to_member_of_incomplete_class_CompletedLater,
            second
        ) as isize);
    let mut obj: p2_pointer_to_member_of_incomplete_class_CompletedLater =
        p2_pointer_to_member_of_incomplete_class_CompletedLater {
            first: 3,
            second: 4,
        };
    assert!(
        ((*(&mut obj as *mut p2_pointer_to_member_of_incomplete_class_CompletedLater)
            .wrapping_byte_offset((*std::cell::LazyCell::force_mut(&mut *&raw mut pm_2)).offset())
            .cast::<i32>())
            == (4))
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_pointer_to_member_of_pointer_to_member_type_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible for p2_pointer_to_member_of_pointer_to_member_type_HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for p2_pointer_to_member_of_pointer_to_member_type_HasTwoInts {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_pointer_to_member_of_pointer_to_member_type_HoldsSelector {
    pub selector: DataMemberPointer,
}
impl IsNothrowMoveConstructible for p2_pointer_to_member_of_pointer_to_member_type_HoldsSelector {
    type Type = TrueType;
}
impl IsCopyConstructible for p2_pointer_to_member_of_pointer_to_member_type_HoldsSelector {
    type Type = TrueType;
}
pub unsafe fn test_4() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p2_pointer_to_member_of_pointer_to_member_type_HoldsSelector,
        selector
    ) as isize);
    let mut holder: p2_pointer_to_member_of_pointer_to_member_type_HoldsSelector =
        p2_pointer_to_member_of_pointer_to_member_type_HoldsSelector {
            selector: DataMemberPointer::from_offset(::std::mem::offset_of!(
                p2_pointer_to_member_of_pointer_to_member_type_HasTwoInts,
                second
            ) as isize),
        };
    let mut obj: p2_pointer_to_member_of_pointer_to_member_type_HasTwoInts =
        p2_pointer_to_member_of_pointer_to_member_type_HasTwoInts {
            first: 3,
            second: 4,
        };
    assert!(
        ((*(&mut obj as *mut p2_pointer_to_member_of_pointer_to_member_type_HasTwoInts)
            .wrapping_byte_offset(
                (*(&mut holder
                    as *mut p2_pointer_to_member_of_pointer_to_member_type_HoldsSelector)
                    .wrapping_byte_offset((pm).offset())
                    .cast::<DataMemberPointer>())
                .offset()
            )
            .cast::<i32>())
            == (4))
    );
    (*(&mut holder as *mut p2_pointer_to_member_of_pointer_to_member_type_HoldsSelector)
        .wrapping_byte_offset((pm).offset())
        .cast::<DataMemberPointer>()) = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p2_pointer_to_member_of_pointer_to_member_type_HasTwoInts,
        first
    ) as isize);
    assert!(
        ((*(&mut obj as *mut p2_pointer_to_member_of_pointer_to_member_type_HasTwoInts)
            .wrapping_byte_offset((holder.selector).offset())
            .cast::<i32>())
            == (3))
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
    test_1();
    test_3();
    test_4();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const pm_2);
}
