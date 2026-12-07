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
pub struct Inner {
    pub values: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl Inner {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Inner {
    fn default() -> Self {
        unsafe {
            Inner {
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
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Outer {
    pub values: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    pub inner: Inner,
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
                inner: <Inner>::default(),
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
                    (UnsafeCxxInitializerList::new([1, 2, 3]))
                        .bind()
                        .as_const_ptr()
                        .cast_mut(),
                ),),
            );
            __v
        },
        inner: Inner {
            values: {
                let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                    ZeroInitialization::zero_init();
                Constructor::constructor(
                    &raw mut __v,
                    (ParameterObject::bind(
                        (UnsafeCxxInitializerList::new([4, 5, 6]))
                            .bind()
                            .as_const_ptr()
                            .cast_mut(),
                    ),),
                );
                __v
            },
        },
    });
    return;
}
pub unsafe fn two_1(
    a: *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    b: *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
) -> i32 {
    return ((*UnsafeCxxVector::element_const(
        (a as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind(),
        0_usize,
    )) + (*UnsafeCxxVector::element_const(
        (b as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind(),
        2_usize,
    )));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut __tmp_0: Outer = ZeroInitialization::zero_init();
        let mut __tmp_1: Outer = ZeroInitialization::zero_init();
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let _a: *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = &(*{
                    make_0(&raw mut __tmp_0);
                    &mut __tmp_0
                })
                .values;
                let _b: *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = &(*{
                    make_0(&raw mut __tmp_1);
                    &mut __tmp_1
                })
                .inner
                .values;
                two_1(_a, _b)
            }),
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
