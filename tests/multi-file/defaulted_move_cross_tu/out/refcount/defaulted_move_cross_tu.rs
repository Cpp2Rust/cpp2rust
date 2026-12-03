extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Memberwise, Swappable,
)]
#[memberwise(move_constructor, move_assign)]
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    #[byte_size(24)]
    pub v: Vec<i32>,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(2)]
    pub n: Box<[i32]>,
}
impl ConstructibleFrom<(i32,)> for S {
    fn constructor(this: Ptr<Self>, (x,): (i32,)) {
        let x: Value<i32> = Rc::new(RefCell::new(x));
        field!(this, v).write(
            (0..({ ((*x.borrow()) as usize) }))
                .map(|_| copy_constructed(x.as_pointer().clone()))
                .collect(),
        );
        field!(this, n).write(Box::new([(*x.borrow()), ((*x.borrow()) + 1)]));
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
impl Default for S {
    fn default() -> Self {
        { <S>::zero_init() }
    }
}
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
#[byte_size(24)]
pub struct T {
    #[offset(0)]
    #[byte_size(24)]
    pub v: Vec<i32>,
}
impl T {
    pub fn size(this: Ptr<Self>) -> i32 {
        return (((*this.upgrade().deref()).v.len()) as i32);
    }
}
impl ConstructibleFrom<()> for T {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, v).write(Vec::new());
    }
}
pub fn sum_0(s: Ptr<S>) -> i32 {
    return ({
        ({ (((*s.upgrade().deref()).v.len()) as i32) } + { (array_elem!(s, n, 0).read()) })
    } + { (array_elem!(s, n, 1).read()) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S, (i32,), (2,));
    assert!((({ sum_0(s.as_pointer(),) }) == 7));
    assert!((({ shuffle_1(3,) }) == 10));
    let t: Value<T> = Rc::new(RefCell::new(T {
        v: Vec::from([1, 2]),
    }));
    assert!((({ T::size(t.as_pointer(),) }) == 2));
    return 0;
}
pub fn shuffle_1(mut x: i32) -> i32 {
    object!(a, S, (i32,), (x,));
    object!(b, S, RvalueRef::bind(a.as_pointer()));
    assert!(({ (*a.borrow()).v.is_empty() }));
    object!(c, S, (i32,), (1,));
    assign!(c = RvalueRef(b));
    assert!(({ (*b.borrow()).v.is_empty() }));
    let t: Value<T> = Rc::new(RefCell::new(T { v: Vec::from([1]) }));
    object!(u, T, RvalueRef::bind(t.as_pointer()));
    object!(w, T);
    assign!(w = RvalueRef(u));
    assert!(
        ((({ T::size(t.as_pointer(),) }) == 0) && (({ T::size(u.as_pointer(),) }) == 0))
            && (({ T::size(w.as_pointer(),) }) == 1)
    );
    return ({ sum_0(c.as_pointer()) });
}
pub fn __cpp2rust_init_globals() {}
