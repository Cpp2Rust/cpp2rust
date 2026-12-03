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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(value(i32))]
#[byte_size(8)]
pub struct p13_3_member_reads_earlier_member_Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl ConstructibleFrom<(i32,)> for p13_3_member_reads_earlier_member_Pair {
    fn constructor(this: Ptr<Self>, (mut first,): (i32,)) {
        field!(this, first).write(first);
        field!(this, second).write((this.with(|__s| __s.first) + 1));
    }
}
impl ConvertibleTo<p13_3_member_reads_earlier_member_Pair> for i32 {}
pub fn test_0() {
    object!(pair, p13_3_member_reads_earlier_member_Pair, (i32,), (5,));
    assert!(({ (*pair.borrow()).first } == 5));
    assert!(({ (*pair.borrow()).second } == 6));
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
