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
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    #[byte_size(24)]
    pub v: Vec<i32>,
    #[offset(24)]
    pub a: i32,
}
impl DefaultConstructible for S {
    fn default_constructor(this: &Ptr<Self>) {
        field!((*this), v).write(Vec::new());
        field!((*this), a).write(0_i32);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
    DefaultConstructible::default_constructor(&s.as_pointer());
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        {
            let __a1 = move_constructed(&__tmp_0.as_pointer());
            (*s.borrow_mut()).v.push(__a1)
        }
    });
    'loop_: for e in IterRange::new(
        field_ref!(s.as_pointer(), v).decay().begin(),
        field_ref!(s.as_pointer(), v).decay().end(),
    ) {
        let mut e: i32 = (e.iter_deref().read());
        (*s.borrow_mut()).a.postfix_inc();
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
