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
impl IsNothrowMoveConstructible for Inner {
    type Type = TrueType;
}
impl IsCopyConstructible for Inner {
    type Type = TrueType;
}
#[repr(C)]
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
impl IsNothrowMoveConstructible for Outer {
    type Type = TrueType;
}
impl IsCopyConstructible for Outer {
    type Type = TrueType;
}
pub unsafe fn make_0(__return: *mut Outer, calls: *mut i32) {
    (*calls).prefix_inc();
    {
        Constructor::constructor(
            (&raw mut (*__return).values),
            ((&mut { CxxInitializerList::new([1, 2, 3]) }).bind_parameter_object(),),
        );
        {
            Constructor::constructor(
                (&raw mut (*&raw mut (*__return).inner).values),
                ((&mut { CxxInitializerList::new([4, 5, 6]) }).bind_parameter_object(),),
            );
        };
        (&raw mut (*__return).name).write(std::mem::transmute(*b"abc\0\0\0\0\0"));
    };
    return;
}
pub unsafe fn sum_1(values: *const CxxVector<i32>) -> i32 {
    let mut total: i32 = 0;
    'loop_: for __begin1 in IterRange::new(
        CxxVector::begin_const((values).bind_lvalue_const()),
        CxxVector::end_const((values).bind_lvalue_const()),
    ) {
        let mut value: i32 = (*__begin1.iter_deref());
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
        (*CxxVector::at(
            (&mut (*{
                make_0(&raw mut __tmp_2, &mut calls);
                &mut __tmp_2
            })
            .values)
                .bind_lvalue(),
            (((calls) - (2)) as usize),
        ))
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
    let mut aggregate: i32 = {
        let mut __tmp_4: Outer = ZeroInitialization::zero_init();
        sum_1(
            &(*{
                {
                    Constructor::constructor(
                        (&raw mut (*&raw mut __tmp_4).values),
                        ((&mut { CxxInitializerList::new([7]) }).bind_parameter_object(),),
                    );
                    {
                        Constructor::constructor(
                            (&raw mut (*&raw mut (*&raw mut __tmp_4).inner).values),
                            ((&mut { CxxInitializerList::new([8, 9]) }).bind_parameter_object(),),
                        );
                    };
                    (&raw mut (*&raw mut __tmp_4).name)
                        .write(std::mem::transmute(*b"x\0\0\0\0\0\0\0"));
                };
                &mut __tmp_4
            })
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
