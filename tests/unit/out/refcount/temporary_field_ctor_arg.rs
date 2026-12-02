extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    CopyConstructible,
    Swappable,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[byte_size(24)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: Vec<i32>,
}
impl DefaultConstructible for Outer {
    fn default_constructor(this: &Ptr<Self>) {
        {
            OuterImpl::construct_1(this);
        }
    }
}
pub fn make_0(this: Ptr<Outer>) {
    this.write(Outer {
        values: Vec::from([1, 2, 3, 4]),
    });
    return;
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[cpp_from(Vec<i32 > , construct, ptr)]
#[byte_size(4)]
pub struct H {
    #[offset(0)]
    pub last: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let h: Value<H> = Rc::new(RefCell::new(<H>::zero_init()));
    {
        let __tmp_1: Value<Outer> = Rc::new(RefCell::new(<Outer>::zero_init()));
        HImpl::construct(&h.as_pointer(), {
            (match {
                ({ make_0(Ptr::clone(&__tmp_1.as_pointer())) });
                __tmp_1.as_pointer()
            } {
                __tmp_0 => field_ref!(__tmp_0, values).as_pointer(),
            })
        })
    };
    printf!(b"%d\n", { (*h.borrow()).last });
    return 0;
}
pub trait HImpl {
    fn construct(&self, values: Ptr<Vec<i32>>);
}
impl HImpl for Ptr<H> {
    fn construct(&self, values: Ptr<Vec<i32>>) {
        field!((*self), last).write((index!(values, 3_usize).read()));
    }
}
pub trait OuterImpl {
    fn construct_1(&self);
}
impl OuterImpl for Ptr<Outer> {
    fn construct_1(&self) {
        field!((*self), values).write(Vec::new());
    }
}
pub fn __cpp2rust_init_globals() {}
