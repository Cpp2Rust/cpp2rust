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
    Swappable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct NoCopy {
    #[offset(0)]
    pub v: i32,
}
impl MoveConstructible for NoCopy {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<NoCopy>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveAssignable for NoCopy {
    fn move_assign(this: &Ptr<Self>, o: Ptr<NoCopy>) -> Ptr<NoCopy> {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return (*this).clone();
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Swappable)]
#[byte_size(4)]
pub struct PrivateCopy {
    #[offset(0)]
    pub v: i32,
}
impl MoveConstructible for PrivateCopy {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<PrivateCopy>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveAssignable for PrivateCopy {
    fn move_assign(this: &Ptr<Self>, o: Ptr<PrivateCopy>) -> Ptr<PrivateCopy> {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return (*this).clone();
    }
}
impl DefaultConstructible for PrivateCopy {
    fn default_constructor(this: &Ptr<Self>) {
        {
            PrivateCopyImpl::construct(this);
        }
    }
}
impl Default for PrivateCopy {
    fn default() -> Self {
        {
            {
                let __v: Value<PrivateCopy> = Rc::new(RefCell::new(<PrivateCopy>::zero_init()));
                PrivateCopyImpl::construct(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible)]
#[byte_size(4)]
pub struct Immovable {
    #[offset(0)]
    pub v: i32,
}
impl DefaultConstructible for Immovable {
    fn default_constructor(this: &Ptr<Self>) {
        {
            ImmovableImpl::construct(this);
        }
    }
}
impl Default for Immovable {
    fn default() -> Self {
        {
            {
                let __v: Value<Immovable> = Rc::new(RefCell::new(<Immovable>::zero_init()));
                ImmovableImpl::construct(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    Destructible,
    DefaultConstructible,
    Memberwise,
    Swappable,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
#[byte_size(8)]
pub struct Container {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: NoCopy,
    #[offset(4)]
    pub tag: i32,
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Swappable, Default,
)]
#[memberwise(move_constructor, move_assign)]
#[byte_size(24)]
pub struct VecHolder {
    #[offset(0)]
    #[byte_size(24)]
    pub items: Vec<NoCopy>,
}
impl DefaultConstructible for VecHolder {
    fn default_constructor(this: &Ptr<Self>) {
        {
            VecHolderImpl::construct_1(this);
        }
    }
}
pub fn bump_0(mut p: Ptr<NoCopy>) {
    field!(p, v).with_mut(|__v| __v.postfix_inc());
}
pub fn bump_ref_1(r: Ptr<Immovable>) {
    field!(r, v).with_mut(|__v| __v.postfix_inc());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<NoCopy> = Rc::new(RefCell::new(<NoCopy>::zero_init()));
    NoCopyImpl::construct(&a.as_pointer(), { 1 });
    let b: Value<NoCopy> = Rc::new(RefCell::new(<NoCopy>::zero_init()));
    MoveConstructible::move_constructor(&b.as_pointer(), { a.as_pointer() });
    assert!(({ (*b.borrow()).v } == 1) && ({ (*a.borrow()).v } == 0));
    ({ MoveAssignable::move_assign(&a.as_pointer(), b.as_pointer()) });
    assert!(({ (*a.borrow()).v } == 1) && ({ (*b.borrow()).v } == 0));
    ({ bump_0((a.as_pointer())) });
    assert!(({ (*a.borrow()).v } == 2));
    let p: Value<PrivateCopy> = Rc::new(RefCell::new(<PrivateCopy>::zero_init()));
    PrivateCopyImpl::construct(&p.as_pointer());
    (*p.borrow_mut()).v = 3;
    let q: Value<PrivateCopy> = Rc::new(RefCell::new(<PrivateCopy>::zero_init()));
    MoveConstructible::move_constructor(&q.as_pointer(), { p.as_pointer() });
    assert!(({ (*q.borrow()).v } == 3) && ({ (*p.borrow()).v } == 0));
    ({ MoveAssignable::move_assign(&p.as_pointer(), q.as_pointer()) });
    assert!(({ (*p.borrow()).v } == 3) && ({ (*q.borrow()).v } == 0));
    let im: Value<Immovable> = Rc::new(RefCell::new(<Immovable>::zero_init()));
    ImmovableImpl::construct(&im.as_pointer());
    (*im.borrow_mut()).v = 4;
    ({ bump_ref_1(im.as_pointer()) });
    let mut pim: Ptr<Immovable> = (im.as_pointer());
    assert!((pim.with(|__s| __s.v) == 5));
    let c: Value<Container> = Rc::new(RefCell::new(Container {
        inner: {
            let __v: Value<NoCopy> = Rc::new(RefCell::new(<NoCopy>::zero_init()));
            NoCopyImpl::construct(&__v.as_pointer(), { 6 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        tag: 7,
    }));
    let d: Value<Container> = Rc::new(RefCell::new(<Container>::zero_init()));
    MoveConstructible::move_constructor(&d.as_pointer(), { c.as_pointer() });
    assert!(
        (({ (*d.borrow()).inner.v } == 6) && ({ (*d.borrow()).tag } == 7))
            && ({ (*c.borrow()).inner.v } == 0)
    );
    let h: Value<VecHolder> = Rc::new(RefCell::new(<VecHolder>::zero_init()));
    VecHolderImpl::construct_1(&h.as_pointer());
    let h2: Value<VecHolder> = Rc::new(RefCell::new(<VecHolder>::zero_init()));
    MoveConstructible::move_constructor(&h2.as_pointer(), { h.as_pointer() });
    assert!(({ ((*h2.borrow()).items.len() == 0_usize) }));
    return 0;
}
impl CopyAssignable for PrivateCopy {
    fn copy_assign(_: &Ptr<Self>, _: Ptr<Self>) -> Ptr<Self> {
        unreachable!("PrivateCopy::copy_assign is never defined")
    }
}
impl CopyConstructible for PrivateCopy {
    fn copy_constructor(_: &Ptr<Self>, _: Ptr<Self>) {
        unreachable!("PrivateCopy::copy_constructor is never defined")
    }
}
pub trait ImmovableImpl {
    fn construct(&self);
}
impl ImmovableImpl for Ptr<Immovable> {
    fn construct(&self) {
        field!((*self), v).write(0);
    }
}
pub trait NoCopyImpl {
    fn construct(&self, v: i32);
}
impl NoCopyImpl for Ptr<NoCopy> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
    }
}
pub trait PrivateCopyImpl {
    fn construct(&self);
}
impl PrivateCopyImpl for Ptr<PrivateCopy> {
    fn construct(&self) {
        field!((*self), v).write(0);
    }
}
pub trait VecHolderImpl {
    fn construct_1(&self);
}
impl VecHolderImpl for Ptr<VecHolder> {
    fn construct_1(&self) {
        field!((*self), items).write(Vec::new());
    }
}
pub fn __cpp2rust_init_globals() {}
