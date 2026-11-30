extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, CppFrom, Destructible, Swappable, Default,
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
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Swappable, Default)]
#[byte_size(8)]
pub struct Container {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: NoCopy,
    #[offset(4)]
    pub tag: i32,
}
impl MoveConstructible for Container {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<Container>) {
        field!((*this), inner).write({
            let __v: Value<NoCopy> = Rc::new(RefCell::new(<NoCopy>::zero_init()));
            MoveConstructible::move_constructor(&__v.as_pointer(), { field_ptr!(_a0, inner) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        field!((*this), tag).write({ (*_a0.upgrade().deref()).tag });
    }
}
impl MoveAssignable for Container {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<Container>) -> Ptr<Container> {
        ({ MoveAssignable::move_assign(&field_ptr!((*this), inner), field_ptr!(_a0, inner)) });
        field!((*this), tag).write({ (*_a0.upgrade().deref()).tag });
        return (*this).clone();
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Swappable, Default)]
#[byte_size(24)]
pub struct VecHolder {
    #[offset(0)]
    #[byte_size(24)]
    pub items: Vec<NoCopy>,
}
impl MoveConstructible for VecHolder {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<VecHolder>) {
        field!((*this), items).write(field!(_a0, items).with_mut(std::mem::take));
    }
}
impl MoveAssignable for VecHolder {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<VecHolder>) -> Ptr<VecHolder> {
        field!((*this), items).with_mut(|__b0| {
            (*__b0) = field!(_a0, items).with_mut(std::mem::take);
        });
        return (*this).clone();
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
    let a: Value<NoCopy> = Rc::new(RefCell::new({
        let __v: Value<NoCopy> = Rc::new(RefCell::new(<NoCopy>::zero_init()));
        NoCopyImpl::construct(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let b: Value<NoCopy> = Rc::new(RefCell::new({
        let __v: Value<NoCopy> = Rc::new(RefCell::new(<NoCopy>::zero_init()));
        MoveConstructible::move_constructor(&__v.as_pointer(), { a.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(({ (*b.borrow()).v } == 1) && ({ (*a.borrow()).v } == 0));
    ({ MoveAssignable::move_assign(&a.as_pointer(), b.as_pointer()) });
    assert!(({ (*a.borrow()).v } == 1) && ({ (*b.borrow()).v } == 0));
    ({ bump_0((a.as_pointer())) });
    assert!(({ (*a.borrow()).v } == 2));
    let p: Value<PrivateCopy> = Rc::new(RefCell::new({
        let __v: Value<PrivateCopy> = Rc::new(RefCell::new(<PrivateCopy>::zero_init()));
        PrivateCopyImpl::construct(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    (*p.borrow_mut()).v = 3;
    let q: Value<PrivateCopy> = Rc::new(RefCell::new({
        let __v: Value<PrivateCopy> = Rc::new(RefCell::new(<PrivateCopy>::zero_init()));
        MoveConstructible::move_constructor(&__v.as_pointer(), { p.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(({ (*q.borrow()).v } == 3) && ({ (*p.borrow()).v } == 0));
    ({ MoveAssignable::move_assign(&p.as_pointer(), q.as_pointer()) });
    assert!(({ (*p.borrow()).v } == 3) && ({ (*q.borrow()).v } == 0));
    let im: Value<Immovable> = Rc::new(RefCell::new({
        let __v: Value<Immovable> = Rc::new(RefCell::new(<Immovable>::zero_init()));
        ImmovableImpl::construct(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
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
    let mut d: Container = {
        let __v: Value<Container> = Rc::new(RefCell::new(<Container>::zero_init()));
        MoveConstructible::move_constructor(&__v.as_pointer(), { c.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!(((d.inner.v == 6) && (d.tag == 7)) && ({ (*c.borrow()).inner.v } == 0));
    let h: Value<VecHolder> = Rc::new(RefCell::new(<VecHolder>::default()));
    let mut h2: VecHolder = {
        let __v: Value<VecHolder> = Rc::new(RefCell::new(<VecHolder>::zero_init()));
        MoveConstructible::move_constructor(&__v.as_pointer(), { h.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((h2.items.len() == 0_usize));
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
pub fn __cpp2rust_init_globals() {}
