#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(mut x: i32) -> i32 {
    return x;
}
pub unsafe fn ptr_1(mut x: *mut i32) -> *mut i32 {
    return x;
}
pub unsafe fn bar_2(x: LvalueRef<i32>) -> LvalueRef<i32> {
    let x = (x.as_ptr() as *mut i32);
    return LvalueRef::bind(x);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct X1 {
    pub v: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct X2 {
    pub v: *mut X1,
}
impl X2 {
    pub unsafe fn get(self: LvalueRef<Self>) -> LvalueRef<X1> {
        let this = (self.as_ptr() as *mut X2);
        return LvalueRef::bind((*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct X3 {
    pub v: *mut X2,
}
impl X3 {
    pub unsafe fn get(self: LvalueRef<Self>) -> *mut X2 {
        let this = (self.as_ptr() as *mut X3);
        return (*this).v;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct X4 {
    pub v: X3,
}
impl X4 {
    pub unsafe fn get(self: LvalueRef<Self>) -> LvalueRef<X3> {
        let this = (self.as_ptr() as *mut X4);
        return LvalueRef::bind(&mut (*this).v);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x1: i32 = 0;
    let mut x2: i32 = foo_0(x1);
    let mut x3: i32 = (((foo_0(x2)) + (foo_0(x1))) + (1));
    x2 += 1;
    x2 += foo_0(x1);
    x3 += (((foo_0(x2)) + (foo_0(x3))) + (1));
    let mut p1: *mut i32 = (&mut x1 as *mut i32);
    let mut p2: *mut i32 = ptr_1(p1);
    p1 = p2;
    p2 = ptr_1(p1);
    let r1: *mut i32 = &mut x1;
    let r2: *mut i32 = ((bar_2(LvalueRef::bind(&mut x1))).as_ptr() as *mut i32);
    let r3: *mut i32 = ((bar_2(LvalueRef::bind(r1))).as_ptr() as *mut i32);
    (*r2) += x1;
    (*r3) += (*r1);
    let mut x4: i32 = (((foo_0(x3)) + (*ptr_1((&mut x3 as *mut i32))))
        + (*((bar_2(LvalueRef::bind(&mut x2))).as_ptr() as *mut i32)));
    let mut a: X1 = X1 { v: 0 };
    let mut b: X2 = X2 { v: &mut a };
    let mut c: X3 = X3 {
        v: (&mut b as *mut X2),
    };
    let mut d: X4 = X4 { v: c };
    (*(*d.v.v).v).v = 0;
    (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr() as *mut X3)))
        .bind_lvalue()
        .get()))
        .bind_lvalue()
        .get())
    .as_ptr() as *mut X1))
        .v = 0;
    d.v.v = (&mut b as *mut X2);
    let r4: *const i32 =
        &(*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr() as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v;
    let r5: *mut X1 = (((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
        as *mut X3)))
        .bind_lvalue()
        .get()))
        .bind_lvalue()
        .get())
    .as_ptr() as *mut X1);
    let mut p: *mut X2 = (&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr() as *mut X3)))
        .bind_lvalue()
        .get();
    let r6: *mut X3 = (((&raw mut d).bind_lvalue().get()).as_ptr() as *mut X3);
    let r7: *mut X3 = &mut d.v;
    let r8: *mut i32 = &mut (*(((&raw mut (*(&raw mut d.v).bind_lvalue().get()))
        .bind_lvalue()
        .get())
    .as_ptr() as *mut X1))
        .v;
    let mut x5: i32 = (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
        as *mut X3)))
        .bind_lvalue()
        .get()))
        .bind_lvalue()
        .get())
    .as_ptr() as *mut X1))
        .v;
    (*((bar_2(LvalueRef::bind(&mut x1))).as_ptr() as *mut i32)) += 10;
    (*((bar_2(LvalueRef::bind(&mut x1))).as_ptr() as *mut i32)).postfix_inc();
    let mut bar_out: i32 = (*((bar_2(LvalueRef::bind(
        &mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v,
    )))
    .as_ptr() as *mut i32));
    let mut bar_inc: i32 =
        (*(*((bar_2(LvalueRef::bind(&mut x1))).as_ptr() as *mut i32)).prefix_inc());
    bar_inc = (*((bar_2(LvalueRef::bind(&mut x1))).as_ptr() as *mut i32)).postfix_inc();
    bar_inc = (((*((bar_2(LvalueRef::bind(&mut x1))).as_ptr() as *mut i32)) + (foo_0(x4))) + (1));
    (*((bar_2(LvalueRef::bind(
        &mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v,
    )))
    .as_ptr() as *mut i32)) += 10;
    (*((bar_2(LvalueRef::bind(
        &mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v,
    )))
    .as_ptr() as *mut i32))
        .postfix_inc();
    let mut bar_inc2: i32 = (*(*((bar_2(LvalueRef::bind(
        &mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v,
    )))
    .as_ptr() as *mut i32))
        .prefix_inc());
    bar_inc2 = (*((bar_2(LvalueRef::bind(
        &mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v,
    )))
    .as_ptr() as *mut i32))
        .postfix_inc();
    (*ptr_1((&mut x1 as *mut i32))).prefix_inc();
    (*ptr_1((&mut x1 as *mut i32))) += 1;
    (*ptr_1(
        (&mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v as *mut i32),
    ))
    .prefix_inc();
    (*ptr_1(
        (&mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v as *mut i32),
    )) += 1;
    (*(&mut (*ptr_1(
        (&mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v as *mut i32),
    )) as *mut i32)) += 1;
    let mut ptr1: i32 = (*ptr_1(
        (&mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v as *mut i32),
    ))
    .postfix_inc();
    let ptr2: *mut i32 = &mut (*ptr_1(
        (&mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v as *mut i32),
    ));
    let mut ptr3: *mut i32 = (&mut (*ptr_1(
        (&mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v as *mut i32),
    )) as *mut i32);
    let mut vptr: i32 = (*ptr_1(
        (&mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v as *mut i32),
    ));
    let mut pref: *mut i32 = ((bar_2(LvalueRef::bind(
        &mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v,
    )))
    .as_ptr() as *mut i32);
    (*((bar_2(LvalueRef::bind(
        &mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
            as *mut X3)))
            .bind_lvalue()
            .get()))
            .bind_lvalue()
            .get())
        .as_ptr() as *mut X1))
            .v,
    )))
    .as_ptr() as *mut i32))
        .postfix_inc();
    assert!(
        ((((*ptr_1(
            (&mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
                as *mut X3)))
                .bind_lvalue()
                .get()))
                .bind_lvalue()
                .get())
            .as_ptr() as *mut X1))
                .v as *mut i32),
        )) + (*((bar_2(LvalueRef::bind(
            &mut (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
                as *mut X3)))
                .bind_lvalue()
                .get()))
                .bind_lvalue()
                .get())
            .as_ptr() as *mut X1))
                .v
        ),))
        .as_ptr() as *mut i32)))
            + (foo_0(
                (*(((&raw mut (*(&raw mut (*(((&raw mut d).bind_lvalue().get()).as_ptr()
                    as *mut X3)))
                    .bind_lvalue()
                    .get()))
                    .bind_lvalue()
                    .get())
                .as_ptr() as *mut X1))
                    .v,
            )))
            == (54))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
