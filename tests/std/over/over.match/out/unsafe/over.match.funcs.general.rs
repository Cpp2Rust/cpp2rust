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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p4_implicit_object_parameter_type_Counter {
    pub value: i32,
}
impl p4_implicit_object_parameter_type_Counter {
    pub unsafe fn get(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const p4_implicit_object_parameter_type_Counter);
        return (*this).value;
    }
    pub unsafe fn bump(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut p4_implicit_object_parameter_type_Counter);
        (*this).value += 1;
    }
    pub unsafe fn get_lvalue(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const p4_implicit_object_parameter_type_Counter);
        return (((*this).value) + (10));
    }
    pub unsafe fn get_rvalue(self: RvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const p4_implicit_object_parameter_type_Counter);
        return (((*this).value) + (20));
    }
    pub unsafe fn bump_lvalue(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut p4_implicit_object_parameter_type_Counter);
        (*this).value += 2;
    }
    pub unsafe fn take(self: RvalueRef<Self>) -> i32 {
        let this = (self.as_ptr() as *mut p4_implicit_object_parameter_type_Counter);
        let mut taken: i32 = (*this).value;
        (*this).value = 0;
        return taken;
    }
    pub unsafe fn sum(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const p4_implicit_object_parameter_type_Counter);
        return (((this.bind_lvalue_const().get()) + (this.bind_lvalue_const().get_lvalue()))
            + ((&raw const (*this)).bind_rvalue_const().get_rvalue()));
    }
    pub unsafe fn bump_twice(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut p4_implicit_object_parameter_type_Counter);
        this.bind_lvalue().bump();
        this.bind_lvalue().bump_lvalue();
    }
    pub unsafe fn consume(self: RvalueRef<Self>) -> i32 {
        let this = (self.as_ptr() as *mut p4_implicit_object_parameter_type_Counter);
        this.bind_lvalue().bump_twice();
        return (((&raw mut (*this)).bind_rvalue().take())
            + ((&raw const (*this)).bind_rvalue_const().get_rvalue()));
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        self.write(<Self as Default>::default());
    }
}
impl Default for p4_implicit_object_parameter_type_Counter {
    fn default() -> Self {
        unsafe { p4_implicit_object_parameter_type_Counter { value: 1 } }
    }
}
pub unsafe fn test_0() {
    let mut counter: p4_implicit_object_parameter_type_Counter =
        <p4_implicit_object_parameter_type_Counter>::default();
    assert!((((&raw const counter).bind_lvalue_const().get()) == (1)));
    (&raw mut counter).bind_lvalue().bump();
    (&raw mut counter).bind_lvalue().bump_lvalue();
    assert!((((&raw const counter).bind_lvalue_const().get_lvalue()) == (14)));
    assert!((((&raw const counter).bind_rvalue_const().get_rvalue()) == (24)));
    assert!((((&raw const counter).bind_lvalue_const().sum()) == (((4) + (14)) + (24))));
    (&raw mut counter).bind_lvalue().bump_twice();
    assert!((((&raw const counter).bind_lvalue_const().get()) == (7)));
    assert!((((&raw mut counter).bind_rvalue().consume()) == ((10) + (20))));
    assert!((((&raw const counter).bind_lvalue_const().get()) == (0)));
    let fixed: p4_implicit_object_parameter_type_Counter =
        <p4_implicit_object_parameter_type_Counter>::default();
    assert!(
        ((((&raw const fixed).bind_lvalue_const().get())
            + ((&raw const fixed).bind_lvalue_const().get_lvalue()))
            == ((1) + (11)))
    );
    assert!((((&raw const fixed).bind_rvalue_const().get_rvalue()) == (21)));
    assert!((((&raw const fixed).bind_lvalue_const().sum()) == (((1) + (11)) + (21))));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter {
    pub value: i32,
}
impl p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter {
    pub unsafe fn bump(self: LvalueRef<Self>) -> i32 {
        let this = (self.as_ptr()
            as *mut p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter);
        (*this).value += 1;
        return (*this).value;
    }
    pub unsafe fn bump_moved(self: LvalueRef<Self>) -> i32 {
        let this = (self.as_ptr()
            as *mut p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter);
        return (&raw mut (*this)).bind_lvalue().bump();
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        self.write(<Self as Default>::default());
    }
}
impl Default for p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter {
    fn default() -> Self {
        unsafe { p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter { value: 1 } }
    }
}
pub unsafe fn make_1() -> p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter {
    return <p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter>::default();
}
pub unsafe fn test_2() {
    {
        temporary!(__tmp_0: p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter = ZeroInitialization::zero_init());
        assert!(
            (((&mut (*(temporary!(
                __tmp_0 =
                    <p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter>::default()
            ))))
                .bind_lvalue()
                .bump())
                == (2))
        )
    };
    {
        temporary!(__tmp_1: p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter = ZeroInitialization::zero_init());
        assert!(
            (((&mut (*(temporary!(__tmp_1 = make_1()))))
                .bind_lvalue()
                .bump())
                == (2))
        )
    };
    let mut counter: p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter =
        <p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter>::default();
    assert!((((&raw mut counter).bind_lvalue().bump()) == (2)));
    assert!((((&raw mut counter).bind_lvalue().bump_moved()) == (3)));
    assert!(((counter.value) == (3)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
