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
pub struct Inner {
    #[offset(0)]
    #[byte_size(24)]
    pub values: Vec<i32>,
}
impl DefaultConstructible for Inner {
    fn default_constructor(this: &Ptr<Self>) {
        {
            InnerImpl::construct_1(this);
        }
    }
}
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
#[byte_size(48)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: Vec<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub inner: Inner,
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
        values: Vec::from([1, 2, 3]),
        inner: Inner {
            values: Vec::from([4, 5, 6]),
        },
    });
    return;
}
pub fn two_1(a: Ptr<Vec<i32>>, b: Ptr<Vec<i32>>) -> i32 {
    return ({ (index!(a, 0_usize).read()) } + { (index!(b, 2_usize).read()) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let __tmp_1: Value<Outer> = Rc::new(RefCell::new(<Outer>::zero_init()));
        let __tmp_3: Value<Outer> = Rc::new(RefCell::new(<Outer>::zero_init()));
        printf!(
            b"%d\n",
            ({
                two_1(
                    (match {
                        ({ make_0(Ptr::clone(&__tmp_1.as_pointer())) });
                        __tmp_1.as_pointer()
                    } {
                        __tmp_0 => field_ref!(__tmp_0, values).as_pointer(),
                    }),
                    (match {
                        ({ make_0(Ptr::clone(&__tmp_3.as_pointer())) });
                        __tmp_3.as_pointer()
                    } {
                        __tmp_2 => field_ref!(field_ptr!(__tmp_2, inner), values).as_pointer(),
                    }),
                )
            })
        )
    };
    return 0;
}
pub trait InnerImpl {
    fn construct_1(&self);
}
impl InnerImpl for Ptr<Inner> {
    fn construct_1(&self) {
        field!((*self), values).write(Vec::new());
    }
}
pub trait OuterImpl {
    fn construct_1(&self);
}
impl OuterImpl for Ptr<Outer> {
    fn construct_1(&self) {
        field!((*self), values).write(Vec::new());
        InnerImpl::construct_1(&field_ptr!(self, inner));
    }
}
pub fn __cpp2rust_init_globals() {}
