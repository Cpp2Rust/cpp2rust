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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Pair {
    pub fn operator_lt(this: Ptr<Self>, other: Ptr<Pair>) -> bool {
        return ({ this.with(|__s| __s.x) } < { other.with(|__s| __s.x) })
            || (({ this.with(|__s| __s.x) } == { other.with(|__s| __s.x) })
                && ({ this.with(|__s| __s.y) } < { other.with(|__s| __s.y) }));
    }
}
impl CppLess for Pair {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        Pair::operator_lt(__lhs.clone(), __rhs.clone())
    }
}
impl CppEq for Pair {
    fn equal(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        !(Pair::operator_lt(__lhs.clone(), __rhs.clone()))
            && !(Pair::operator_lt(__rhs.clone(), __lhs.clone()))
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let pair1: Value<Pair> = Rc::new(RefCell::new(Pair { x: 1, y: 2 }));
    let pair2: Value<Pair> = Rc::new(RefCell::new(Pair { x: 1, y: 3 }));
    assert!(({ Pair::operator_lt(pair1.as_pointer(), pair2.as_pointer(),) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
