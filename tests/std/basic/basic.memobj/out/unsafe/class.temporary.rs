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
#[derive(
    Clone, VaArg, CppRecord, DefaultInitializable, Memberwise, CopyConstructible, Swappable,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, Pointer<Const<libc::c_char >>)]
pub struct p4_pointer_into_argument_temporary_Text {
    pub chars: Vec<libc::c_char>,
}
impl p4_pointer_into_argument_temporary_Text {
    pub unsafe fn constructor_1(this: *mut Self, chars: Pointer<Const<libc::c_char>>) {
        let mut chars = (chars.as_ptr() as *const libc::c_char);
        (&raw mut (*this).chars).write(
            std::slice::from_raw_parts(
                chars,
                (0..).take_while(|&i| *chars.add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn data(this: *const Self) -> *const libc::c_char {
        return (*this).chars.as_ptr();
    }
}
pub unsafe fn data_of_0(
    text: *const p4_pointer_into_argument_temporary_Text,
) -> *const libc::c_char {
    return p4_pointer_into_argument_temporary_Text::data(&raw const (*text));
}
pub unsafe fn make_1(__return: *mut p4_pointer_into_argument_temporary_Text) {
    p4_pointer_into_argument_temporary_Text::constructor_1(
        __return,
        Pointer::bind(c"hello".as_ptr()),
    );
    return;
}
pub unsafe fn test_2() {
    let mut first: libc::c_char = (*({
        let mut _text: p4_pointer_into_argument_temporary_Text = ZeroInitialization::zero_init();
        make_1(&raw mut _text);
        data_of_0(&mut _text)
    }));
    assert!(((first as i32) == (('h' as libc::c_char) as i32)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
