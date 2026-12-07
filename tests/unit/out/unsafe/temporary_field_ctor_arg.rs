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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Outer {
    pub values: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl Outer {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Outer {
    fn default() -> Self {
        unsafe {
            Outer {
                values: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
pub unsafe fn make_0(__return: *mut Outer) {
    __return.write(Outer {
        values: {
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(
                &raw mut __v,
                (ParameterObject::bind(
                    (UnsafeCxxInitializerList::new([1, 2, 3, 4]))
                        .bind()
                        .as_const_ptr()
                        .cast_mut(),
                ),),
            );
            __v
        },
    });
    return;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
pub struct H {
    pub last: i32,
}
impl H {
    pub unsafe fn constructor_1(
        this: *mut Self,
        values: LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>,
    ) {
        let values = (values.as_ptr() as *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>);
        (&raw mut (*this).last).write(*UnsafeCxxVector::element_const(
            (values as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind(),
            3_usize,
        ));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(h, H, |h| {
        let mut __tmp_0: Outer = ZeroInitialization::zero_init();
        H::constructor_1(
            h,
            LvalueRef::bind(
                &(*{
                    make_0(&raw mut __tmp_0);
                    &mut __tmp_0
                })
                .values,
            ),
        )
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (h.last));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
