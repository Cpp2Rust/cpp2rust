#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct StructWithCtor {
    #[offset(0)]
    x1_: i32,
    #[offset(4)]
    x2_: i32,
}
impl StructWithCtor {
    pub fn constructor_1(self: Ptr<Self>, mut x1: i32, mut x2: i32) {
        field!(self, x1_).write(x1);
        field!(self, x2_).write(x2);
        field!(self, x1_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(self, x2_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn x1(self: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = self.as_pointer();
        return LvalueRef::bind(field_ptr!(this, x1_));
    }
    pub fn x2(self: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = self.as_pointer();
        return LvalueRef::bind(field_ptr!(this, x2_));
    }
}
pub fn foo_0(x: LvalueRef<i32>) -> LvalueRef<i32> {
    let x = x.as_pointer();
    return LvalueRef::bind((x).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Value_ {
    #[offset(0)]
    pub v: i32,
}
impl Value_ {
    pub fn constructor_1(self: Ptr<Self>, mut u: i32) {
        field!(self, v).write(u);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Ptr_ {
    #[offset(0)]
    #[byte_size(4)]
    pub v1: Value_,
    #[offset(4)]
    #[byte_size(4)]
    pub v2: Value_,
}
impl Ptr_ {
    pub fn constructor_1(self: Ptr<Self>) {
        Value_::constructor_1(field_ptr!(self, v1), 11);
        Value_::constructor_1(field_ptr!(self, v2), 22);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(struct_with_ctor, StructWithCtor::constructor_1(1, 2));
    let x: Value<i32> = Rc::new(RefCell::new(3));
    assert!(
        ((((({ foo_0(LvalueRef::bind(x.as_pointer()),) })
            .as_pointer()
            .read())
            == 3)
            && ((({ struct_with_ctor.as_pointer().bind_lvalue_const().x1() })
                .as_pointer()
                .read())
                == 2))
            && ((({ struct_with_ctor.as_pointer().bind_lvalue_const().x2() })
                .as_pointer()
                .read())
                == 1))
    );
    object!(p, Ptr_::constructor_1());
    assert!(({ (*p.borrow()).v1.v } == 11));
    assert!(({ (*p.borrow()).v2.v } == 22));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
