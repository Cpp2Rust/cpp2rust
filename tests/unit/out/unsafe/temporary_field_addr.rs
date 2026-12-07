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
    pub name: [libc::c_char; 8],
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
                name: [(0 as libc::c_char); 8],
            }
        }
    }
}
pub unsafe fn make_0(__return: *mut Outer, calls: *mut i32) {
    (*calls).prefix_inc();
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
        name: std::mem::transmute(*b"abc\0\0\0\0\0"),
    });
    return;
}
pub unsafe fn sum_1(values: *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>) -> i32 {
    let mut total: i32 = 0;
    'loop_: for value in IterRange::new(
        UnsafeCxxVector::begin_const(
            (values as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind(),
        ),
        UnsafeCxxVector::end_const(
            (values as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind(),
        ),
    ) {
        let mut value: i32 = (*value.iter_deref());
        total += value;
    }
    return total;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut calls: i32 = 0;
    let mut member: i32 = {
        let mut __tmp_0: Outer = ZeroInitialization::zero_init();
        sum_1(
            &(*{
                make_0(&raw mut __tmp_0, &mut calls);
                &mut __tmp_0
            })
            .values,
        )
    };
    let mut nested: i32 = {
        let mut __tmp_1: Outer = ZeroInitialization::zero_init();
        sum_1(
            &(*{
                make_0(&raw mut __tmp_1, &mut calls);
                &mut __tmp_1
            })
            .inner
            .values,
        )
    };
    let mut element: i32 = {
        let mut __tmp_2: Outer = ZeroInitialization::zero_init();
        *UnsafeCxxVector::at(
            (&mut (*{
                make_0(&raw mut __tmp_2, &mut calls);
                &mut __tmp_2
            })
            .values as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                .bind(),
            (((calls) - (2)) as usize),
        )
    };
    let mut length: usize = {
        let mut __tmp_3: Outer = ZeroInitialization::zero_init();
        libc::strlen(
            ((*{
                make_0(&raw mut __tmp_3, &mut calls);
                &mut __tmp_3
            })
            .name
            .as_mut_ptr())
            .cast_const(),
        )
    };
    let mut aggregate: i32 = sum_1(
        &Outer {
            values: {
                let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                    ZeroInitialization::zero_init();
                Constructor::constructor(
                    &raw mut __v,
                    (ParameterObject::bind(
                        (UnsafeCxxInitializerList::new([7]))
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
                            (UnsafeCxxInitializerList::new([8, 9]))
                                .bind()
                                .as_const_ptr()
                                .cast_mut(),
                        ),),
                    );
                    __v
                },
            },
            name: std::mem::transmute(*b"x\0\0\0\0\0\0\0"),
        }
        .inner
        .values,
    );
    libc::printf(
        c"%d %d %d %zu %d %d\n".as_ptr() as *const libc::c_char,
        (member),
        (nested),
        (element),
        (length),
        (aggregate),
        (calls),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
