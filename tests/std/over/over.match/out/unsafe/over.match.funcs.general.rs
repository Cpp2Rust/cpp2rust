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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct p4_implicit_object_parameter_type_Counter {
    pub value: i32,
}
impl p4_implicit_object_parameter_type_Counter {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const p4_implicit_object_parameter_type_Counter);
        return (*this).value;
    }
    pub unsafe fn bump(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p4_implicit_object_parameter_type_Counter);
        (*this).value += 1;
    }
    pub unsafe fn get_lvalue(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const p4_implicit_object_parameter_type_Counter);
        return (((*this).value) + (10));
    }
    pub unsafe fn get_rvalue(this: RvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const p4_implicit_object_parameter_type_Counter);
        return (((*this).value) + (20));
    }
    pub unsafe fn bump_lvalue(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p4_implicit_object_parameter_type_Counter);
        (*this).value += 2;
    }
    pub unsafe fn take(this: RvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut p4_implicit_object_parameter_type_Counter);
        let mut taken: i32 = (*this).value;
        (*this).value = 0;
        return taken;
    }
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const p4_implicit_object_parameter_type_Counter);
        return (((p4_implicit_object_parameter_type_Counter::get(LvalueRef::bind(this)))
            + (p4_implicit_object_parameter_type_Counter::get_lvalue(LvalueRef::bind(this))))
            + (p4_implicit_object_parameter_type_Counter::get_rvalue(RvalueRef::bind(
                &raw const (*this),
            ))));
    }
    pub unsafe fn bump_twice(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p4_implicit_object_parameter_type_Counter);
        p4_implicit_object_parameter_type_Counter::bump(LvalueRef::bind(this));
        p4_implicit_object_parameter_type_Counter::bump_lvalue(LvalueRef::bind(this));
    }
    pub unsafe fn consume(this: RvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut p4_implicit_object_parameter_type_Counter);
        p4_implicit_object_parameter_type_Counter::bump_twice(LvalueRef::bind(this));
        return ((p4_implicit_object_parameter_type_Counter::take(RvalueRef::bind(
            &raw mut (*this),
        ))) + (p4_implicit_object_parameter_type_Counter::get_rvalue(RvalueRef::bind(
            &raw const (*this),
        ))));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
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
    assert!(
        ((p4_implicit_object_parameter_type_Counter::get(LvalueRef::bind(&raw const counter),))
            == (1))
    );
    p4_implicit_object_parameter_type_Counter::bump(LvalueRef::bind(&raw mut counter));
    p4_implicit_object_parameter_type_Counter::bump_lvalue(LvalueRef::bind(&raw mut counter));
    assert!(
        ((p4_implicit_object_parameter_type_Counter::get_lvalue(LvalueRef::bind(
            &raw const counter
        ),)) == (14))
    );
    assert!(
        ((p4_implicit_object_parameter_type_Counter::get_rvalue(RvalueRef::bind(
            &raw const counter
        ),)) == (24))
    );
    assert!(
        ((p4_implicit_object_parameter_type_Counter::sum(LvalueRef::bind(&raw const counter),))
            == (((4) + (14)) + (24)))
    );
    p4_implicit_object_parameter_type_Counter::bump_twice(LvalueRef::bind(&raw mut counter));
    assert!(
        ((p4_implicit_object_parameter_type_Counter::get(LvalueRef::bind(&raw const counter),))
            == (7))
    );
    assert!(
        ((p4_implicit_object_parameter_type_Counter::consume(RvalueRef::bind(&raw mut counter),))
            == ((10) + (20)))
    );
    assert!(
        ((p4_implicit_object_parameter_type_Counter::get(LvalueRef::bind(&raw const counter),))
            == (0))
    );
    let fixed: p4_implicit_object_parameter_type_Counter =
        <p4_implicit_object_parameter_type_Counter>::default();
    assert!(
        (((p4_implicit_object_parameter_type_Counter::get(LvalueRef::bind(&raw const fixed),))
            + (p4_implicit_object_parameter_type_Counter::get_lvalue(LvalueRef::bind(
                &raw const fixed
            ),)))
            == ((1) + (11)))
    );
    assert!(
        ((p4_implicit_object_parameter_type_Counter::get_rvalue(RvalueRef::bind(
            &raw const fixed
        ),)) == (21))
    );
    assert!(
        ((p4_implicit_object_parameter_type_Counter::sum(LvalueRef::bind(&raw const fixed),))
            == (((1) + (11)) + (21)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter {
    pub value: i32,
}
impl p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter {
    pub unsafe fn bump(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr()
            as *mut p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter);
        (*this).value += 1;
        return (*this).value;
    }
    pub unsafe fn bump_moved(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr()
            as *mut p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter);
        return p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter::bump(
            LvalueRef::bind(&raw mut (*this)),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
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
        assert!((( ( p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter :: bump ( LvalueRef::bind(&mut ( * (temporary!(__tmp_0 = <p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter >::default() ) ) ) ) , ) ) == ( 2 ) ) ))
    };
    {
        temporary!(__tmp_1: p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter = ZeroInitialization::zero_init());
        assert!(
            ((p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter::bump(
                LvalueRef::bind(&mut (*(temporary!(__tmp_1 = make_1())))),
            )) == (2))
        )
    };
    let mut counter: p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter =
        <p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter>::default();
    assert!(
        ((p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter::bump(
            LvalueRef::bind(&raw mut counter),
        )) == (2))
    );
    assert!(
        ((p5_rvalue_binds_to_unqualified_implicit_object_parameter_Counter::bump_moved(
            LvalueRef::bind(&raw mut counter),
        )) == (3))
    );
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
