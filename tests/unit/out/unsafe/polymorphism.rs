#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe trait Animal {
    unsafe fn bark(&self) -> bool;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct Dog {
    __empty: u8,
}
impl Dog {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__empty).write(0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct Cat {
    __empty: u8,
}
impl Cat {
    unsafe fn meow(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const Cat);
        return true;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__empty).write(0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Parser {
    pub value: i32,
}
impl Parser {
    pub unsafe fn fail(this: LvalueRef<Const<Self>>) -> ! {
        let this = (this.as_ptr() as *const Parser);
        libcc2rs::cpp2rust_exit(((*this).value));
    }
    pub unsafe fn parse(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut Parser);
        if ((x) > (0)) {
            return x;
        }
        Parser::fail(LvalueRef::bind((this).cast_const()));
    }
    pub unsafe fn parse_static(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut Parser);
        if ((x) > (0)) {
            return x;
        }
        Parser::fail_with(x);
    }
}
impl Parser {
    pub unsafe fn fail_with(mut code: i32) -> ! {
        libcc2rs::cpp2rust_exit((code));
    }
}
pub unsafe trait Reporter {
    unsafe fn report(&mut self, code: i32);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct Exiter {
    __empty: u8,
}
impl Exiter {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__empty).write(0);
    }
}
pub unsafe fn parse_virtual_0(mut reporter: *mut dyn Reporter, mut x: i32) -> i32 {
    if ((x) > (0)) {
        return x;
    }
    (*reporter).report(x);
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fail {
    pub offset: i32,
}
impl Fail {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut code: i32) {
        let this = (this.as_ptr() as *const Fail);
        libcc2rs::cpp2rust_exit(((code) + ((*this).offset)));
    }
}
pub unsafe fn parse_operator_1(mut x: i32) -> i32 {
    if ((x) > (0)) {
        return x;
    }
    let mut fail: Fail = Fail { offset: 0 };
    Fail::operator_call(LvalueRef::bind(&raw const fail), x);
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn fail_template_2(mut code: i32) -> ! {
    libcc2rs::cpp2rust_exit((code as i32));
}
pub unsafe fn fail_template_3(mut code: i64) -> ! {
    libcc2rs::cpp2rust_exit((code as i32));
}
pub unsafe fn parse_template_4(mut x: i32) -> i32 {
    if ((x) > (0)) {
        return x;
    }
    fail_template_2(x);
}
pub unsafe fn parse_lambda_5(mut x: i32) -> i32 {
    let mut fail: FnPtr<fn(i32)> = FnPtr::<fn(i32)>::new(|mut code: i32| unsafe {
        libcc2rs::cpp2rust_exit((code));
    });
    if ((x) > (0)) {
        return x;
    }
    fail.call(x);
    return 0;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(dog, Dog::constructor_1());
    let mut animal: *mut dyn Animal = (&mut dog as *mut Dog);
    let mut eat1: bool = (*(animal).cast_const()).bark();
    object!(cat, Cat::constructor_1());
    animal = (&mut cat as *mut Cat);
    let mut eat2: bool = (*(animal).cast_const()).bark();
    assert!(((eat1) && (!(eat2))));
    let mut parser: Parser = Parser { value: 0 };
    assert!(((Parser::parse(LvalueRef::bind(&raw mut parser), 1,)) == (1)));
    assert!(((Parser::parse_static(LvalueRef::bind(&raw mut parser), 2,)) == (2)));
    object!(exiter, Exiter::constructor_1());
    let mut reporter: *mut dyn Reporter = (&mut exiter as *mut Exiter);
    assert!(((parse_virtual_0(reporter, 3,)) == (3)));
    assert!(((parse_operator_1(4,)) == (4)));
    assert!(((parse_template_4(5,)) == (5)));
    assert!(((parse_lambda_5(6,)) == (6)));
    let mut fail: Option<unsafe fn(i32)> = Some(std::mem::transmute::<
        unsafe fn(i32) -> !,
        unsafe fn(i32),
    >(Parser::fail_with));
    assert!(
        ((fail)
            == (Some(std::mem::transmute::<unsafe fn(i32) -> !, unsafe fn(i32)>(
                Parser::fail_with
            ))))
    );
    let mut other: Option<unsafe fn(i64)> = Some(std::mem::transmute::<
        unsafe fn(i64) -> !,
        unsafe fn(i64),
    >(fail_template_3));
    assert!((!((other).is_none())));
    Parser::parse(LvalueRef::bind(&raw mut parser), 0);
    return 1;
}
unsafe impl Animal for Cat {
    unsafe fn bark(&self) -> bool {
        return false;
    }
}
unsafe impl Animal for Dog {
    unsafe fn bark(&self) -> bool {
        return true;
    }
}
unsafe impl Reporter for Exiter {
    unsafe fn report(&mut self, code: i32) {
        libcc2rs::cpp2rust_exit((code));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
