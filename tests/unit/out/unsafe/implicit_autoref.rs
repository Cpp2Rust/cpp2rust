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
pub struct Holder {
    pub v: CxxVector<i32>,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).v));
    }
}
pub unsafe fn write_through_0(mut p: *mut i32) {
    (*p) = 42;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| {
        DefaultConstructible::default_constructor((v))
    });
    {
        temporary!(__tmp_0: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_0 = 10);
                &mut __tmp_0
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_1 = 20);
                &mut __tmp_1
            })
            .bind_rvalue(),
        )
    };
    let mut p: *mut CxxVector<i32> = (&mut v as *mut CxxVector<i32>);
    let mut a: i32 = (*CxxVector::element((p).bind_lvalue(), 0_usize));
    (*CxxVector::element((p).bind_lvalue(), 1_usize)) = 30;
    object!(h, Holder::constructor_1());
    {
        temporary!(__tmp_2: i32 );
        CxxVector::push_back_rvalue(
            (&mut (*&mut h).v).bind_lvalue(),
            ({
                temporary!(__tmp_2 = 40);
                &mut __tmp_2
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_3: i32 );
        CxxVector::push_back_rvalue(
            (&mut (*&mut h).v).bind_lvalue(),
            ({
                temporary!(__tmp_3 = 50);
                &mut __tmp_3
            })
            .bind_rvalue(),
        )
    };
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    let mut b: i32 = (*CxxVector::element((&mut (*(hp)).v).bind_lvalue(), 0_usize));
    (*CxxVector::element((&mut (*(hp)).v).bind_lvalue(), 1_usize)) = 60;
    assert!(((a) == (10)));
    assert!(((*CxxVector::element((p).bind_lvalue(), 1_usize)) == (30)));
    assert!(((b) == (40)));
    assert!(((*CxxVector::element((&mut (*(hp)).v).bind_lvalue(), 1_usize)) == (60)));
    write_through_0((&mut *CxxVector::at((p).bind_lvalue(), 0_usize)));
    assert!(((*CxxVector::element((p).bind_lvalue(), 0_usize)) == (42)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
