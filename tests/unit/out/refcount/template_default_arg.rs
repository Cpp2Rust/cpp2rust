extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<()> for A {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, v).write(1);
    }
}
impl ConstructibleFrom<(i32,)> for A {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
    }
}
impl ConvertibleTo<A> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for A {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <A as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<A> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for A {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <A as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<A> for RvalueRef<i32> {}
impl Default for A {
    fn default() -> Self {
        {
            {
                let __v: Value<A> = Rc::new(RefCell::new(<A>::zero_init()));
                <A as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct B {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<()> for B {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, v).write(2);
    }
}
impl Default for B {
    fn default() -> Self {
        {
            {
                let __v: Value<B> = Rc::new(RefCell::new(<B>::zero_init()));
                <B as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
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
#[byte_size(4)]
pub struct NoDefault {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<(i32,)> for NoDefault {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
    }
}
impl ConvertibleTo<NoDefault> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for NoDefault {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <NoDefault as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<NoDefault> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for NoDefault {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <NoDefault as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<NoDefault> for RvalueRef<i32> {}
pub fn used_0(mut x: A) -> i32 {
    return x.v;
}
pub fn used_1(mut x: B) -> i32 {
    return x.v;
}
pub fn scaled_2(mut x: A, mut n: i32) -> i32 {
    return (x.v * n);
}
pub fn always_given_3(mut x: NoDefault) -> i32 {
    return x.v;
}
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
#[byte_size(4)]
pub struct S_NoDefault_ {
    #[offset(0)]
    pub v: i32,
}
impl S_NoDefault_ {
    pub fn get(this: Ptr<Self>, mut t: NoDefault) -> i32 {
        return (this.with(|__s| __s.v) + t.v);
    }
}
impl ConstructibleFrom<(i32,)> for S_NoDefault_ {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
    }
}
impl ConvertibleTo<S_NoDefault_> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for S_NoDefault_ {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <S_NoDefault_ as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<S_NoDefault_> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for S_NoDefault_ {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <S_NoDefault_ as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<S_NoDefault_> for RvalueRef<i32> {}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(
        (({
            used_0({
                let __v: Value<A> = Rc::new(RefCell::new(<A>::zero_init()));
                <A as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 1)
    );
    assert!(
        (({
            used_0({
                let __v: Value<A> = Rc::new(RefCell::new(<A>::zero_init()));
                <A as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (5,));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 5)
    );
    assert!(
        (({
            used_1({
                let __v: Value<B> = Rc::new(RefCell::new(<B>::zero_init()));
                <B as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 2)
    );
    assert!(
        (({
            scaled_2(
                {
                    let __v: Value<A> = Rc::new(RefCell::new(<A>::zero_init()));
                    <A as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (3,));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                (4usize as i32),
            )
        }) == (3 * (4usize as i32)))
    );
    assert!(
        (({
            scaled_2(
                {
                    let __v: Value<A> = Rc::new(RefCell::new(<A>::zero_init()));
                    <A as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (3,));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                2,
            )
        }) == 6)
    );
    assert!(
        (({
            always_given_3({
                let __v: Value<NoDefault> = Rc::new(RefCell::new(<NoDefault>::zero_init()));
                <NoDefault as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (3,));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 3)
    );
    object!(s, S_NoDefault_, (i32,), (1,));
    assert!(
        (({
            S_NoDefault_::get(s.as_pointer(), {
                let __v: Value<NoDefault> = Rc::new(RefCell::new(<NoDefault>::zero_init()));
                <NoDefault as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (4,));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 5)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
