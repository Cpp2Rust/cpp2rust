#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static total_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn const_method(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) * 2);
    }
    pub fn mut_method(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        {
            field!(this, v).with_mut(|__v| *__v = *__v + 1)
        };
    }
    pub fn constructor_1(self: Ptr<Self>, mut init: i32) {
        field!(self, v).write(init);
        ({ self.clone().bind_lvalue().mut_method() });
        let __rhs = ({ self.clone().bind_lvalue_const().const_method() });
        total_0.with(|rc| *rc.borrow_mut() += __rhs);
    }
}
impl Destructible for S {
    fn destroy(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        ({ this.clone().bind_lvalue().mut_method() });
        let __rhs = ({ this.clone().bind_lvalue_const().const_method() });
        total_0.with(|rc| *rc.borrow_mut() += __rhs);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Point {
    pub fn constructor_1(self: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(self, x).write(x);
        field!(self, y).write(y);
    }
    pub fn constructor_2(self: Ptr<Self>, mut v: i32) {
        Point::constructor_1(self.clone(), v, (v + 1));
        {
            field!(self, y).with_mut(|__v| *__v = *__v * 10)
        };
    }
    pub fn constructor_3(self: Ptr<Self>) {
        Point::constructor_2(self.clone(), 4);
        {
            field!(self, x).with_mut(|__v| *__v = *__v + 100)
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(s, S::constructor_1(3));
        assert!(({ (*s.borrow()).v } == 4));
        assert!((total_0.with(|rc| *rc.borrow()) == 8));
    }
    assert!((total_0.with(|rc| *rc.borrow()) == 18));
    object!(p, Point::constructor_3());
    assert!(({ (*p.borrow()).x } == 104));
    assert!(({ (*p.borrow()).y } == 50));
    object!(q, Point::constructor_2(7));
    assert!(({ (*q.borrow()).x } == 7));
    assert!(({ (*q.borrow()).y } == 80));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = total_0.with(|_| ());
}
