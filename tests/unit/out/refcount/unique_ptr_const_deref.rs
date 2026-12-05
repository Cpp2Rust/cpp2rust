extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub val: Option<Value<i32>>,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Holder {
    fn default() -> Self {
        { Holder { val: None } }
    }
}
pub fn read_val_0(mut h: Ptr<Holder>) -> i32 {
    return (h.with(|__s| __s.val.clone()).as_pointer().read());
}
pub fn write_val_1(mut h: Ptr<Holder>, mut v: i32) {
    h.with(|__s| __s.val.clone()).as_pointer().write(v);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let h: Value<Holder> = Rc::new(RefCell::new(<Holder>::default()));
    {
        (*h.borrow_mut()).val = Some(Rc::new(RefCell::new(10))).take();
    };
    ({ write_val_1((h.as_pointer()), 42) });
    assert!((({ read_val_0((h.as_pointer()),) }) == 42));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
