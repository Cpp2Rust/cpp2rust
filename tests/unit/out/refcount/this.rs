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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(16)]
pub struct S {
    #[offset(0)]
    pub a_: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub self__: Ptr<S>,
}
impl S {
    pub fn construct_1(this: Ptr<Self>, mut a: i32, mut other: Ptr<S>) {
        field!(this, a_).write(a);
        field!(this, self__).write(Ptr::<S>::null());
        if (this == other) {
            field!(this, self__).write(Ptr::<S>::null());
        }
    }
    pub fn returns_this_reference(this: Ptr<Self>) -> Ptr<S> {
        return (this).clone();
    }
    pub fn returns_this_pointer(this: Ptr<Self>) -> Ptr<S> {
        return (this).clone();
    }
    pub fn inc(this: Ptr<Self>) -> Ptr<S> {
        field!(this, a_).with_mut(|__v| __v.postfix_inc());
        return (this).clone();
    }
    pub fn set_from_this(this: Ptr<Self>) {
        field!(this, a_).write((this.with(|__s| __s.a_) + 1));
    }
    pub fn get(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.a_);
    }
    pub fn twice(this: Ptr<Self>) -> i32 {
        return (({ S::get(this.clone()) }) * 2);
    }
    pub fn link(this: Ptr<Self>) {
        field!(this, self__).write((this).clone());
    }
    pub fn bump_me(this: Ptr<Self>) {
        ({ bump_0((this).clone()) });
    }
    pub fn cref(this: Ptr<Self>) -> Ptr<S> {
        return (this).clone();
    }
    pub fn is(this: Ptr<Self>, mut o: Ptr<S>) -> bool {
        return (o == this);
    }
    pub fn destroy(this: Ptr<Self>) {
        this.delete();
    }
    pub fn reset(this: Ptr<Self>) {
        let __rhs = {
            let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
            <S as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (0,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        this.write(__rhs);
    }
    pub fn copy_if_different_const(this: Ptr<Self>, mut other: Ptr<S>) -> bool {
        if (this == other) {
            return false;
        }
        field!(this, a_).write(other.with(|__s| __s.a_));
        field!(this, self__).write(other.with(|__s| __s.self__.clone()));
        return true;
    }
    pub fn copy_if_different(this: Ptr<Self>, mut other: Ptr<S>) -> bool {
        if (this == other) {
            return false;
        }
        field!(this, a_).write(other.with(|__s| __s.a_));
        field!(this, self__).write(other.with(|__s| __s.self__.clone()));
        return true;
    }
}
impl ConstructibleFrom<(i32,)> for S {
    fn constructor(this: Ptr<Self>, (mut a,): (i32,)) {
        field!(this, a_).write(a);
        field!(this, self__).write(Ptr::<S>::null());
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
impl ConstructibleFrom<(i32, Ptr<S>)> for S {
    fn constructor(this: Ptr<Self>, (mut a, mut other): (i32, Ptr<S>)) {
        field!(this, a_).write(a);
        field!(this, self__).write(Ptr::<S>::null());
        if (this == other) {
            field!(this, self__).write(Ptr::<S>::null());
        } else {
            field!(this, self__).write((other).clone());
        }
    }
}
pub fn bump_0(mut p: Ptr<S>) {
    field!(p, a_).with_mut(|__v| __v.postfix_inc());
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
pub struct D {
    #[offset(0)]
    pub a_: i32,
}
impl ConstructibleFrom<(i32,)> for D {
    fn constructor(this: Ptr<Self>, (mut a,): (i32,)) {
        field!(this, a_).write(a);
        {
            field!(this, a_).with_mut(|__v| *__v = *__v * 2)
        };
    }
}
impl ConvertibleTo<D> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for D {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <D as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<D> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for D {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <D as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<D> for RvalueRef<i32> {}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S, (i32,), (1,));
    let ref_: Ptr<S> = ({ S::returns_this_reference(s.as_pointer()) });
    field!(ref_, a_).with_mut(|__v| __v.postfix_inc());
    assert!(({ (*s.borrow()).a_ } == 2));
    let mut ptr: Ptr<S> = ({ S::returns_this_pointer(s.as_pointer()) });
    field!(ptr, a_).with_mut(|__v| __v.postfix_inc());
    assert!(({ (*s.borrow()).a_ } == 3));
    ({ S::inc(({ S::inc(({ S::inc(s.as_pointer()) })) })) });
    assert!(({ (*s.borrow()).a_ } == 6));
    ({ S::set_from_this(s.as_pointer()) });
    assert!(({ (*s.borrow()).a_ } == 7));
    assert!((({ S::twice(s.as_pointer(),) }) == 14));
    ({ S::link(s.as_pointer()) });
    assert!(({ { (*s.borrow()).self__.clone() } } == { (s.as_pointer()) }));
    field!({ (*s.borrow()).self__.clone() }, a_).with_mut(|__v| __v.postfix_inc());
    assert!(({ (*s.borrow()).a_ } == 8));
    ({ S::bump_me(s.as_pointer()) });
    assert!(({ (*s.borrow()).a_ } == 9));
    object!(d, D, (i32,), (3,));
    assert!(({ (*d.borrow()).a_ } == 6));
    let cr: Ptr<S> = ({ S::cref(s.as_pointer()) });
    assert!((cr.with(|__s| __s.a_) == 9));
    object!(t, S, (i32,), (0,));
    assert!(({ S::is(s.as_pointer(), (s.as_pointer()),) }));
    assert!(!({ S::is(s.as_pointer(), (t.as_pointer()),) }));
    let mut p: Ptr<S> = {
        let __p = Ptr::alloc(<S>::zero_init());
        <S as ConstructibleFrom<(i32,)>>::constructor(__p.clone(), (1,));
        __p
    };
    let mut q: Ptr<S> = ({ S::returns_this_pointer((p).clone()) });
    field!(q, a_).with_mut(|__v| __v.postfix_inc());
    assert!((p.with(|__s| __s.a_) == 2));
    p.delete();
    let mut h: Ptr<S> = {
        let __p = Ptr::alloc(<S>::zero_init());
        <S as ConstructibleFrom<(i32,)>>::constructor(__p.clone(), (5,));
        __p
    };
    ({ S::destroy((h).clone()) });
    ({ S::reset(s.as_pointer()) });
    assert!(({ (*s.borrow()).a_ } == 0));
    assert!(({ (*s.borrow()).self__.clone() }).is_null());
    assert!(
        ((({ S::copy_if_different(s.as_pointer(), (s.as_pointer()),) }) as i32) == (false as i32))
    );
    assert!(
        ((({ S::copy_if_different_const(s.as_pointer(), (s.as_pointer()),) }) as i32)
            == (false as i32))
    );
    object!(other, S, (i32,), (22,));
    assert!(
        ((({ S::copy_if_different(s.as_pointer(), (other.as_pointer()),) }) as i32)
            == (true as i32))
    );
    assert!(({ (*s.borrow()).a_ } == { (*other.borrow()).a_ }));
    assert!(({ { (*s.borrow()).self__.clone() } } == { { (*other.borrow()).self__.clone() } }));
    object!(u, S, (i32, Ptr<S>,), (1, (s.as_pointer()),));
    assert!(({ { (*u.borrow()).self__.clone() } } == { (s.as_pointer()) }));
    let s_const: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        <S as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (100,));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    object!(u1, S::construct_1(1, (s_const.as_pointer())));
    assert!(({ (*u1.borrow()).self__.clone() }).is_null());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
