extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn operator_lt_0(x: Ptr<S>, y: Ptr<S>) -> bool {
    return ({ x.with(|__s| __s.data_) } < { y.with(|__s| __s.data_) });
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Memberwise, Default,
)]
#[memberwise(move_constructor)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    data_: i32,
}
impl ConstructibleFrom<(i32,)> for S {
    fn constructor(this: Ptr<Self>, (mut data,): (i32,)) {
        field!(this, data_).write(data);
    }
}
impl ConvertibleTo<S> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for S {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <S as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<S> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for S {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <S as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<S> for RvalueRef<i32> {}
impl CppLess for S {
    fn less(x: Ptr<Self>, y: Ptr<Self>) -> bool {
        operator_lt_0(x.clone(), y.clone())
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, S, (i32,), (1,));
    object!(b, S, (i32,), (2,));
    object!(c, S, (i32,), (1,));
    assert!(({ WeaklyEqualityComparableWith::equal(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ operator_lt_0(a.as_pointer(), b.as_pointer(),) }));
    assert!(!({ operator_lt_0(b.as_pointer(), a.as_pointer(),) }));
    return 0;
}
impl WeaklyEqualityComparableWith for S {
    fn equal(x: Ptr<S>, y: Ptr<S>) -> bool {
        return ({ x.with(|__s| __s.data_) } == { y.with(|__s| __s.data_) });
    }
}
pub fn __cpp2rust_init_globals() {}
