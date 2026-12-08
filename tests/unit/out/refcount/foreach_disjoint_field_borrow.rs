extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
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
        field!(this, v).write({
            object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>);
            move_constructed(&__v.as_pointer())
        });
        field!(this, a).write(0_i32);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S::constructor_1());
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (field_ptr!(s.as_pointer(), v)).bind_lvalue(),
            (__tmp_0.as_pointer()).bind_rvalue(),
        )
    });
    'loop_: for e in Iterator::new(
        CxxVector::begin((field_ptr!(s.as_pointer(), v)).bind_lvalue()),
        CxxVector::end((field_ptr!(s.as_pointer(), v)).bind_lvalue()),
    ) {
        let mut e: i32 = (Indirection::indirection(((e).clone()).bind_lvalue_const())
            .as_pointer()
            .read());
        PrefixIncrement::prefix_increment((field_ptr!(s.as_pointer(), a)).bind_lvalue());
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
