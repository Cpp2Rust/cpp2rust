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
}
impl Outer {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).values));
        Inner::constructor_1(&raw mut (*this).inner);
    }
}
pub unsafe fn make_0(__return: *mut Outer) {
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
        }
    };
    return;
}
pub unsafe fn two_1(a: *const CxxVector<i32>, b: *const CxxVector<i32>) -> i32 {
    return ((*CxxVector::element_const((a).bind_lvalue_const(), 0_usize))
        + (*CxxVector::element_const((b).bind_lvalue_const(), 2_usize)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_4: Outer  = ZeroInitialization::zero_init());
        temporary!(__tmp_5: Outer  = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let _a: *const CxxVector<i32> = &(*({
                    temporary!(__tmp_4, make_0(&raw mut __tmp_4,));
                    &mut __tmp_4
                }))
                .values;
                let _b: *const CxxVector<i32> = &(*({
                    temporary!(__tmp_5, make_0(&raw mut __tmp_5,));
                    &mut __tmp_5
                }))
                .inner
                .values;
                two_1(_a, _b)
            }),
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
