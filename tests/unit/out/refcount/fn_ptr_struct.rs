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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(16)]
pub struct Handler {
    #[offset(0)]
    pub tag: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub cb: FnPtr<fn(i32) -> i32>,
}
pub fn double_it_0(mut x: i32) -> i32 {
    return (x * 2);
}
pub fn negate_1(mut x: i32) -> i32 {
    return -x;
}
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
#[byte_size(1)]
pub struct S {}
impl S {
    pub fn pick_1(mut x: i32) -> i32 {
        return (x + 1);
    }
    pub fn pick_2(mut x: i64) -> i32 {
        return ((x as i32) + 2);
    }
    pub fn solo(mut x: i32) -> i32 {
        return (x + 3);
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub data_: i32,
}
impl MoveOnly {
    pub fn get(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.data_);
    }
}
impl ConstructibleFrom<(i32,)> for MoveOnly {
    fn constructor(this: Ptr<Self>, (mut data,): (i32,)) {
        field!(this, data_).write(data);
    }
}
impl ConvertibleTo<MoveOnly> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for MoveOnly {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <MoveOnly as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<MoveOnly> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for MoveOnly {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <MoveOnly as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<MoveOnly> for RvalueRef<i32> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for MoveOnly {
    fn constructor(this: Ptr<Self>, (x,): (RvalueRef<MoveOnly>,)) {
        let x = x.as_pointer();
        field!(this, data_).write(x.with(|__s| __s.data_));
        field!(x, data_).write(0);
    }
}
impl MoveConstructible for MoveOnly {}
impl ConvertibleTo<MoveOnly> for RvalueRef<MoveOnly> {}
pub fn make_move_only_2(__return: Ptr<MoveOnly>) {
    ConvertibleTo::convert(4, __return.clone());
    return;
}
pub fn scale_move_only_3(__return: Ptr<MoveOnly>, x: Ptr<MoveOnly>) {
    ConvertibleTo::convert((({ MoveOnly::get((x).clone()) }) * 10), __return.clone());
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut p1: FnPtr<fn(i32) -> i32> = (FnPtr::<fn(i32) -> i32>::new(S::pick_1));
    let mut p2: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(S::solo);
    assert!((({ p1.call(5,) }) == 6));
    assert!((({ p2.call(5,) }) == 8));
    assert!((({ S::pick_2(5_i64,) }) == 7));
    let mut h3: Handler = Handler {
        tag: 3,
        cb: (FnPtr::<fn(i32) -> i32>::new(S::pick_1)),
    };
    assert!((({ h3.cb.call(1,) }) == 2));
    let mut h1: Handler = Handler {
        tag: 1,
        cb: FnPtr::<fn(i32) -> i32>::new(double_it_0),
    };
    let mut h2: Handler = Handler {
        tag: 2,
        cb: FnPtr::<fn(i32) -> i32>::new(negate_1),
    };
    assert!(!((h1.cb).is_null()));
    assert!((({ h1.cb.call(5,) }) == 10));
    assert!((({ h2.cb.call(7,) }) == -7_i32));
    h1.cb = FnPtr::<fn(i32) -> i32>::new(negate_1);
    assert!((({ h1.cb.call(3,) }) == -3_i32));
    assert!(({ (h1.cb).clone() } == { (h2.cb).clone() }));
    let mut mk: FnPtr<fn(Ptr<MoveOnly>)> = FnPtr::<fn(Ptr<MoveOnly>)>::new(make_move_only_2);
    object!(m, MoveOnly, |m| ({ mk.call(Ptr::clone(&m.clone()),) }));
    assert!((({ MoveOnly::get(m.as_pointer(),) }) == 4));
    let mut sc: FnPtr<fn(Ptr<MoveOnly>, Ptr<MoveOnly>)> =
        FnPtr::<fn(Ptr<MoveOnly>, Ptr<MoveOnly>)>::new(scale_move_only_3);
    object!(n, MoveOnly, |n| ({
        let _arg0: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        <MoveOnly as ConstructibleFrom<(RvalueRef<MoveOnly>,)>>::constructor(
            _arg0.as_pointer(),
            (RvalueRef::bind(m.as_pointer()),),
        );
        sc.call(Ptr::clone(&n.clone()), _arg0.as_pointer())
    }));
    assert!((({ MoveOnly::get(n.as_pointer(),) }) == 40));
    assert!((({ MoveOnly::get(m.as_pointer(),) }) == 0));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
