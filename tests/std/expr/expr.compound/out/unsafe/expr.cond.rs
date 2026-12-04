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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct p7_4_pointer_to_member_and_null_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
pub unsafe fn second_or_null_0(mut choose_second: bool) -> DataMemberPointer {
    return if choose_second {
        DataMemberPointer::from_offset(::std::mem::offset_of!(
            p7_4_pointer_to_member_and_null_HasTwoInts,
            second
        ) as isize)
    } else {
        DataMemberPointer::null()
    };
}
pub unsafe fn test_1() {
    let mut obj: p7_4_pointer_to_member_and_null_HasTwoInts =
        p7_4_pointer_to_member_and_null_HasTwoInts {
            first: 3,
            second: 4,
        };
    assert!((unsafe { second_or_null_0(false,) }).is_null());
    assert!(
        ((unsafe { second_or_null_0(true,) })
            == (DataMemberPointer::from_offset(::std::mem::offset_of!(
                p7_4_pointer_to_member_and_null_HasTwoInts,
                second
            ) as isize)))
    );
    assert!(
        ((*(&mut obj as *mut p7_4_pointer_to_member_and_null_HasTwoInts)
            .wrapping_byte_offset((unsafe { second_or_null_0(true,) }).offset())
            .cast::<i32>())
            == (4))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_1() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
