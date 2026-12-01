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
    CopyAssignable,
    Swappable,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
#[byte_size(24)]
pub struct Inner {
    #[offset(0)]
    #[byte_size(24)]
    pub values: Vec<i32>,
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
    CopyAssignable,
    Swappable,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
#[byte_size(48)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: Vec<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub inner: Inner,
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
    printf!(
        b"%d\n",
        ({
            two_1(
                (match Rc::new(RefCell::new({
                    let __v: Value<Outer> = Rc::new(RefCell::new(<Outer>::zero_init()));
                    ({ make_0(Ptr::clone(&__v.as_pointer())) });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }))
                .as_pointer()
                {
                    __tmp_0 => field_ref!(__tmp_0, values).as_pointer(),
                }),
                (match Rc::new(RefCell::new({
                    let __v: Value<Outer> = Rc::new(RefCell::new(<Outer>::zero_init()));
                    ({ make_0(Ptr::clone(&__v.as_pointer())) });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }))
                .as_pointer()
                {
                    __tmp_1 => field_ref!(field_ptr!(__tmp_1, inner), values).as_pointer(),
                }),
            )
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
