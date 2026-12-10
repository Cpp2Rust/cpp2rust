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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Inner {
    pub values: CxxVector<i32>,
}
impl Inner {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).values));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Outer {
    pub values: CxxVector<i32>,
    pub inner: Inner,
    pub name: [libc::c_char; 8],
}
impl Outer {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).values));
        Inner::constructor_1(&raw mut (*this).inner);
        (&raw mut (*this).name).write([(0 as libc::c_char); 8]);
    }
}
pub unsafe fn make_0(__return: *mut Outer, calls: *mut i32) {
    (*calls).prefix_inc();
    {
        temporary!(__tmp_1: [ i32 ; 3] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        temporary!(__tmp_3: [ i32 ; 3] );
        temporary!(__tmp_2: CxxInitializerList<i32> );
        {
            Constructor::constructor(
                (&raw mut (*__return).values),
                (({
                    temporary!(
                        __tmp_0 = CxxInitializerList::new(
                            ({
                                temporary!(__tmp_1 = [1, 2, 3,]);
                                &mut __tmp_1
                            } as *const i32),
                            3
                        )
                    );
                    &mut __tmp_0
                })
                .bind_parameter_object(),),
            );
            {
                Constructor::constructor(
                    (&raw mut (*&raw mut (*__return).inner).values),
                    (({
                        temporary!(
                            __tmp_2 = CxxInitializerList::new(
                                ({
                                    temporary!(__tmp_3 = [4, 5, 6,]);
                                    &mut __tmp_3
                                } as *const i32),
                                3
                            )
                        );
                        &mut __tmp_2
                    })
                    .bind_parameter_object(),),
                );
            };
            (&raw mut (*__return).name).write(std::mem::transmute(*b"abc\0\0\0\0\0"));
        }
    };
    return;
}
pub unsafe fn sum_1(values: *const CxxVector<i32>) -> i32 {
    let mut total: i32 = 0;
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin_const((values).bind_lvalue_const()),
            CxxVector::end_const((values).bind_lvalue_const()),
        ) {
            let mut value: i32 =
                (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            total += value;
        }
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
        temporary!(__tmp_4: Outer  = ZeroInitialization::zero_init());
        sum_1(
            &(*({
                temporary!(__tmp_4, make_0(&raw mut __tmp_4, &mut calls,));
                &mut __tmp_4
            }))
            .values,
        )
    };
    let mut nested: i32 = {
        temporary!(__tmp_5: Outer  = ZeroInitialization::zero_init());
        sum_1(
            &(*({
                temporary!(__tmp_5, make_0(&raw mut __tmp_5, &mut calls,));
                &mut __tmp_5
            }))
            .inner
            .values,
        )
    };
    let mut element: i32 = {
        temporary!(__tmp_6: Outer  = ZeroInitialization::zero_init());
        (*CxxVector::at(
            (&mut (*{
                temporary!(__tmp_6, make_0(&raw mut __tmp_6, &mut calls,));
                &mut __tmp_6
            })
            .values)
                .bind_lvalue(),
            (((calls) - (2)) as usize),
        ))
    };
    let mut length: usize = {
        temporary!(__tmp_7: Outer  = ZeroInitialization::zero_init());
        libc::strlen(
            ((*({
                temporary!(__tmp_7, make_0(&raw mut __tmp_7, &mut calls,));
                &mut __tmp_7
            }))
            .name
            .as_mut_ptr())
            .cast_const(),
        )
    };
    let mut aggregate: i32 = {
        temporary!(__tmp_10: [ i32 ; 1] );
        temporary!(__tmp_9: CxxInitializerList<i32> );
        temporary!(__tmp_12: [ i32 ; 2] );
        temporary!(__tmp_11: CxxInitializerList<i32> );
        temporary!(__tmp_8: Outer  = ZeroInitialization::zero_init());
        sum_1(
            &(*({
                temporary!(__tmp_8, {
                    Constructor::constructor(
                        (&raw mut (*&raw mut __tmp_8).values),
                        (({
                            temporary!(
                                __tmp_9 = CxxInitializerList::new(
                                    ({
                                        temporary!(__tmp_10 = [7,]);
                                        &mut __tmp_10
                                    } as *const i32),
                                    1
                                )
                            );
                            &mut __tmp_9
                        })
                        .bind_parameter_object(),),
                    );
                    {
                        Constructor::constructor(
                            (&raw mut (*&raw mut (*&raw mut __tmp_8).inner).values),
                            (({
                                temporary!(
                                    __tmp_11 = CxxInitializerList::new(
                                        ({
                                            temporary!(__tmp_12 = [8, 9,]);
                                            &mut __tmp_12
                                        } as *const i32),
                                        2
                                    )
                                );
                                &mut __tmp_11
                            })
                            .bind_parameter_object(),),
                        );
                    };
                    (&raw mut (*&raw mut __tmp_8).name)
                        .write(std::mem::transmute(*b"x\0\0\0\0\0\0\0"));
                });
                &mut __tmp_8
            }))
            .inner
            .values,
        )
    };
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
