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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
    #[offset(24)]
    pub a: i32,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, v)));
        field!(this, a).write(0_i32);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S::constructor_1());
    CxxVector::push_back_rvalue(
        (field_ptr!(s.as_pointer(), v)).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin(
            (field_ptr!(s.as_pointer(), v)).bind_lvalue()
        )));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end(
            (field_ptr!(s.as_pointer(), v)).bind_lvalue()
        )));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut e: i32 = (({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer()
            .read());
            (*s.borrow_mut()).a.postfix_inc();
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
