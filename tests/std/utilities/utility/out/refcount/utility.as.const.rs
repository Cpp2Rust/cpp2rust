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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_as_const_Counter {
    #[offset(0)]
    pub value: i32,
}
impl p1_as_const_Counter {
    pub fn get_1(this: LvalueRef<p1_as_const_Counter>) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.value) + 1);
    }
    pub fn get_2(this: LvalueRef<Const<p1_as_const_Counter>>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.value);
    }
}
pub fn test_0() {
    let number: Value<i32> = Rc::new(RefCell::new(3));
    let ref_: Ptr<i32> = number.as_pointer();
    assert!(({ (ref_).clone() } == { (number.as_pointer()) }));
    (*number.borrow_mut()) = 4;
    assert!(((ref_.read()) == 4));
    assert!(({ ((*number.borrow()) == 4) }));
    let mut pointer: Ptr<i32> = (number.as_pointer());
    assert!(({ (pointer).clone() } == { (number.as_pointer()) }));
    let counter: Value<p1_as_const_Counter> =
        Rc::new(RefCell::new(p1_as_const_Counter { value: 5 }));
    assert!((({ p1_as_const_Counter::get_2(LvalueRef::bind(counter.as_pointer()),) }) == 5));
    assert!((({ p1_as_const_Counter::get_1(LvalueRef::bind(counter.as_pointer()),) }) == 6));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
