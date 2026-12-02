extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl MoveConstructible for MoveOnly {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<MoveOnly>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible)]
#[byte_size(4)]
pub struct ConstMove {
    #[offset(0)]
    pub mark: i32,
}
impl DefaultConstructible for ConstMove {
    fn default_constructor(this: &Ptr<Self>) {
        field!((*this), mark).write(0);
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        {
            {
                let __v: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::zero_init()));
                DefaultConstructible::default_constructor(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    CopyAssignable,
    MoveAssignable,
    Swappable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(12)]
pub struct ThrowingMove {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl CopyConstructible for ThrowingMove {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<ThrowingMove>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!((*this), copies).write((o.with(|__s| __s.copies) + 1));
        field!((*this), moves).write(o.with(|__s| __s.moves));
    }
}
impl MoveConstructible for ThrowingMove {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<ThrowingMove>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!((*this), copies).write(o.with(|__s| __s.copies));
        field!((*this), moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
impl Clone for ThrowingMove {
    fn clone(&self) -> Self {
        let __src: Value<ThrowingMove> = Rc::new(RefCell::new(ThrowingMove {
            v: self.v.clone(),
            copies: self.copies.clone(),
            moves: self.moves.clone(),
        }));
        let __v: Value<ThrowingMove> = Rc::new(RefCell::new(<ThrowingMove>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    CopyAssignable,
    MoveAssignable,
    Swappable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(12)]
pub struct NoexceptMove {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl CopyConstructible for NoexceptMove {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<NoexceptMove>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!((*this), copies).write((o.with(|__s| __s.copies) + 1));
        field!((*this), moves).write(o.with(|__s| __s.moves));
    }
}
impl MoveConstructible for NoexceptMove {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<NoexceptMove>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!((*this), copies).write(o.with(|__s| __s.copies));
        field!((*this), moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
impl Clone for NoexceptMove {
    fn clone(&self) -> Self {
        let __src: Value<NoexceptMove> = Rc::new(RefCell::new(NoexceptMove {
            v: self.v.clone(),
            copies: self.copies.clone(),
            moves: self.moves.clone(),
        }));
        let __v: Value<NoexceptMove> = Rc::new(RefCell::new(<NoexceptMove>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
pub fn by_value_0(mut m: MoveOnly) -> i32 {
    return m.v;
}
pub fn make_1(this: Ptr<MoveOnly>, mut v: i32) {
    let m: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveOnlyImpl::construct(&m.as_pointer(), { v });
    MoveConstructible::move_constructor(&this, { m.as_pointer() });
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveOnlyImpl::construct(&a.as_pointer(), { 1 });
    let b: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveConstructible::move_constructor(&b.as_pointer(), { a.as_pointer() });
    assert!(({ (*b.borrow()).v } == 1));
    assert!(({ (*a.borrow()).v } == 0));
    let c: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveConstructible::move_constructor(&c.as_pointer(), { b.as_pointer() });
    assert!(({ (*c.borrow()).v } == 1));
    assert!(({ (*b.borrow()).v } == 0));
    let d: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveConstructible::move_constructor(&d.as_pointer(), { c.as_pointer() });
    assert!(({ (*d.borrow()).v } == 1));
    assert!(({ (*c.borrow()).v } == 0));
    let e: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    ({ make_1(Ptr::clone(&e.as_pointer()), 5) });
    assert!(({ (*e.borrow()).v } == 5));
    assert!(
        (({
            by_value_0({
                let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
                MoveOnlyImpl::construct(&__v.as_pointer(), { 6 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 6)
    );
    assert!(
        (({
            by_value_0({
                let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
                MoveConstructible::move_constructor(&__v.as_pointer(), { e.as_pointer() });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 5)
    );
    assert!(({ (*e.borrow()).v } == 0));
    let mut vec_: Vec<MoveOnly> = Vec::new();
    {
        let __tmp_1: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        match ({
            MoveOnlyImpl::construct(&__tmp_1.as_pointer(), { 7 });
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => {
                let __a1 = {
                    let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
                    MoveConstructible::move_constructor(&__v.as_pointer(), { (__tmp_0).clone() });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                vec_.push(__a1)
            }
        }
    };
    let f: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveOnlyImpl::construct(&f.as_pointer(), { 8 });
    {
        let __a1 = {
            let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
            MoveConstructible::move_constructor(&__v.as_pointer(), { f.as_pointer() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        vec_.push(__a1)
    };
    assert!((vec_[0_usize].v == 7) && (vec_[1_usize].v == 8));
    assert!(({ (*f.borrow()).v } == 0));
    let m: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::zero_init()));
    DefaultConstructible::default_constructor(&m.as_pointer());
    let m1: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::zero_init()));
    ConstMoveImpl::construct_1(&m1.as_pointer(), { m.as_pointer() });
    let cm: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::zero_init()));
    DefaultConstructible::default_constructor(&cm.as_pointer());
    let m2: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::zero_init()));
    ConstMoveImpl::construct_2(&m2.as_pointer(), { cm.as_pointer() });
    assert!(({ (*m1.borrow()).mark } == 1));
    assert!(({ (*m2.borrow()).mark } == 10));
    let t: Value<ThrowingMove> = Rc::new(RefCell::new(<ThrowingMove>::zero_init()));
    ThrowingMoveImpl::construct(&t.as_pointer(), { 1 });
    let t1: Value<ThrowingMove> = Rc::new(RefCell::new(<ThrowingMove>::zero_init()));
    CopyConstructible::copy_constructor(&t1.as_pointer(), { t.as_pointer() });
    assert!(({ (*t1.borrow()).v } == 1));
    assert!(({ (*t1.borrow()).copies } == 1));
    assert!(({ (*t1.borrow()).moves } == 0));
    assert!(({ (*t.borrow()).v } == 1));
    let n: Value<NoexceptMove> = Rc::new(RefCell::new(<NoexceptMove>::zero_init()));
    NoexceptMoveImpl::construct(&n.as_pointer(), { 2 });
    let n1: Value<NoexceptMove> = Rc::new(RefCell::new(<NoexceptMove>::zero_init()));
    MoveConstructible::move_constructor(&n1.as_pointer(), { n.as_pointer() });
    assert!(({ (*n1.borrow()).v } == 2));
    assert!(({ (*n1.borrow()).copies } == 0));
    assert!(({ (*n1.borrow()).moves } == 1));
    assert!(({ (*n.borrow()).v } == 0));
    let g: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveOnlyImpl::construct(&g.as_pointer(), { 3 });
    let g1: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveConstructible::move_constructor(&g1.as_pointer(), { g.as_pointer() });
    assert!(({ (*g1.borrow()).v } == 3));
    assert!(({ (*g.borrow()).v } == 0));
    return 0;
}
pub trait ConstMoveImpl {
    fn construct_1(&self, o: Ptr<ConstMove>);
    fn construct_2(&self, o: Ptr<ConstMove>);
}
impl ConstMoveImpl for Ptr<ConstMove> {
    fn construct_1(&self, o: Ptr<ConstMove>) {
        field!((*self), mark).write((o.with(|__s| __s.mark) + 1));
    }
    fn construct_2(&self, o: Ptr<ConstMove>) {
        field!((*self), mark).write((o.with(|__s| __s.mark) + 10));
    }
}
pub trait MoveOnlyImpl {
    fn construct(&self, v: i32);
}
impl MoveOnlyImpl for Ptr<MoveOnly> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
    }
}
pub trait NoexceptMoveImpl {
    fn construct(&self, v: i32);
}
impl NoexceptMoveImpl for Ptr<NoexceptMove> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
        field!((*self), copies).write(0);
        field!((*self), moves).write(0);
    }
}
pub trait ThrowingMoveImpl {
    fn construct(&self, v: i32);
}
impl ThrowingMoveImpl for Ptr<ThrowingMove> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
        field!((*self), copies).write(0);
        field!((*self), moves).write(0);
    }
}
pub fn __cpp2rust_init_globals() {}
