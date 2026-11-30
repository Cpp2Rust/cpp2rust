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
    CopyConstructible,
    CopyAssignable,
    Default,
)]
#[byte_size(24)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: Vec<i32>,
}
pub fn make_0() -> Outer {
    return Outer {
        values: Vec::from([1, 2, 3, 4]),
    };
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
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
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
    let mut h: H = {
        let __v: Value<H> = Rc::new(RefCell::new(<H>::zero_init()));
        HImpl::construct(&__v.as_pointer(), {
            (match Rc::new(RefCell::new(({ make_0() }))).as_pointer() {
                __tmp_0 => field_ref!(__tmp_0, values).as_pointer(),
            })
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    printf!(b"%d\n", h.last);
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
impl MoveAssignable for Outer {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<Outer>) -> Ptr<Outer> {
        field!((*this), values).with_mut(|__b0| {
            (*__b0) = field!(_a0, values).with_mut(std::mem::take);
        });
        return (*this).clone();
    }
}
impl MoveConstructible for Outer {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<Outer>) {
        field!((*this), values).write(field!(_a0, values).with_mut(std::mem::take));
    }
}
pub fn __cpp2rust_init_globals() {}
