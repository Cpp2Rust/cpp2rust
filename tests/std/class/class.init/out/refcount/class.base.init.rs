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
)]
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
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p13_3_member_reads_earlier_member_Pair {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p13_3_member_reads_earlier_member_Pair as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p13_3_member_reads_earlier_member_Pair> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p13_3_member_reads_earlier_member_Pair {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p13_3_member_reads_earlier_member_Pair as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p13_3_member_reads_earlier_member_Pair> for RvalueRef<i32> {}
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
