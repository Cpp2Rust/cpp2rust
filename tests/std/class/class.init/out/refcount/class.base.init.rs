extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
#[cpp_from(i32, construct, value)]
#[byte_size(8)]
pub struct p13_3_member_reads_earlier_member_Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn test_0() {
    let mut pair: p13_3_member_reads_earlier_member_Pair = {
        let __v: Value<p13_3_member_reads_earlier_member_Pair> = Rc::new(RefCell::new(
            <p13_3_member_reads_earlier_member_Pair>::zero_init(),
        ));
        p13_3_member_reads_earlier_member_PairImpl::construct(&__v.as_pointer(), { 5 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((pair.first == 5));
    assert!((pair.second == 6));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
pub trait p13_3_member_reads_earlier_member_PairImpl {
    fn construct(&self, first: i32);
}
impl p13_3_member_reads_earlier_member_PairImpl for Ptr<p13_3_member_reads_earlier_member_Pair> {
    fn construct(&self, mut first: i32) {
        field!((*self), first).write(first);
        field!((*self), second).write(((*self).with(|__s| __s.first) + 1));
    }
}
pub fn __cpp2rust_init_globals() {}
