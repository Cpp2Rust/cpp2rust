extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
impl WeaklyEqualityComparableWith for S {
    fn equal(this: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        let x: Ptr<S> = this.clone().clone();
        let y: Ptr<S> = __rhs.clone();
        return ({ x.with(|__s| __s.data_) } == { y.with(|__s| __s.data_) });
    }
}
pub fn operator_lt_0(x: Ptr<S>, y: Ptr<S>) -> bool {
    return ({ x.with(|__s| __s.data_) } < { y.with(|__s| __s.data_) });
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    CppFrom,
    DefaultInitializable,
    Memberwise,
    Default,
)]
#[memberwise(move_constructor)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    data_: i32,
}
impl S {
    pub fn construct(this: Ptr<Self>, mut data: i32) {
        field!(this, data_).write(data);
    }
}
impl CppLess for S {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        operator_lt_0(__lhs.clone(), __rhs.clone())
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, S(1));
    object!(b, S(2));
    object!(c, S(1));
    assert!(({ WeaklyEqualityComparableWith::equal(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ operator_lt_0(a.as_pointer(), b.as_pointer(),) }));
    assert!(!({ operator_lt_0(b.as_pointer(), a.as_pointer(),) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
