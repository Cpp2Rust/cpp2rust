extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, MoveCtor, CppFrom, MoveAssign, Default,
)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct NoCopy {
    #[offset(0)]
    pub v: i32,
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, MoveCtor, MoveAssign)]
#[byte_size(4)]
pub struct PrivateCopy {
    #[offset(0)]
    pub v: i32,
}
impl Default for PrivateCopy {
    fn default() -> Self {
        {
            {
                let __v: Value<PrivateCopy> = Rc::new(RefCell::new(<PrivateCopy>::zero_init()));
                PrivateCopyImpl::new(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg)]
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
                ImmovableImpl::new(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, MoveCtor, MoveAssign, Default)]
#[byte_size(8)]
pub struct Container {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: NoCopy,
    #[offset(4)]
    pub tag: i32,
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, MoveCtor, MoveAssign, Default)]
#[byte_size(24)]
pub struct VecHolder {
    #[offset(0)]
    #[byte_size(24)]
    pub items: Vec<NoCopy>,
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
        NoCopyImpl::new(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let b: Value<NoCopy> = Rc::new(RefCell::new({
        let __v: Value<NoCopy> = Rc::new(RefCell::new(<NoCopy>::zero_init()));
        NoCopyImpl::move_from(&__v.as_pointer(), { a.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(({ ({ (*b.borrow()).v } == 1) && ({ (*a.borrow()).v } == 0) }));
    ({ NoCopyImpl::move_assign(&a.as_pointer(), b.as_pointer()) });
    assert!(({ ({ (*a.borrow()).v } == 1) && ({ (*b.borrow()).v } == 0) }));
    ({ bump_0((a.as_pointer())) });
    assert!(({ ({ (*a.borrow()).v } == 2) }));
    let p: Value<PrivateCopy> = Rc::new(RefCell::new({
        let __v: Value<PrivateCopy> = Rc::new(RefCell::new(<PrivateCopy>::zero_init()));
        PrivateCopyImpl::new(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    (*p.borrow_mut()).v = 3;
    let q: Value<PrivateCopy> = Rc::new(RefCell::new({
        let __v: Value<PrivateCopy> = Rc::new(RefCell::new(<PrivateCopy>::zero_init()));
        PrivateCopyImpl::move_from(&__v.as_pointer(), { p.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(({ ({ (*q.borrow()).v } == 3) && ({ (*p.borrow()).v } == 0) }));
    ({ PrivateCopyImpl::move_assign(&p.as_pointer(), q.as_pointer()) });
    assert!(({ ({ (*p.borrow()).v } == 3) && ({ (*q.borrow()).v } == 0) }));
    let im: Value<Immovable> = Rc::new(RefCell::new({
        let __v: Value<Immovable> = Rc::new(RefCell::new(<Immovable>::zero_init()));
        ImmovableImpl::new(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    (*im.borrow_mut()).v = 4;
    ({ bump_ref_1(im.as_pointer()) });
    let mut pim: Ptr<Immovable> = (im.as_pointer());
    assert!((pim.with(|__s| __s.v) == 5));
    let c: Value<Container> = Rc::new(RefCell::new(Container {
        inner: {
            let __v: Value<NoCopy> = Rc::new(RefCell::new(<NoCopy>::zero_init()));
            NoCopyImpl::new(&__v.as_pointer(), { 6 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        tag: 7,
    }));
    let mut d: Container = {
        let __v: Value<Container> = Rc::new(RefCell::new(<Container>::zero_init()));
        ContainerImpl::move_from(&__v.as_pointer(), { c.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!(({ ((d.inner.v == 6) && (d.tag == 7)) && ({ (*c.borrow()).inner.v } == 0) }));
    let h: Value<VecHolder> = Rc::new(RefCell::new(<VecHolder>::default()));
    let mut h2: VecHolder = {
        let __v: Value<VecHolder> = Rc::new(RefCell::new(<VecHolder>::zero_init()));
        VecHolderImpl::move_from(&__v.as_pointer(), { h.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((h2.items.len() == 0_usize));
    return 0;
}
pub trait ContainerImpl {
    fn move_from(&self, _a0: Ptr<Container>);
    fn move_assign(&self, _a0: Ptr<Container>) -> Ptr<Container>;
}
impl ContainerImpl for Ptr<Container> {
    fn move_from(&self, _a0: Ptr<Container>) {
        {
            let __f = {
                let __v: Value<NoCopy> = Rc::new(RefCell::new(<NoCopy>::zero_init()));
                NoCopyImpl::move_from(&__v.as_pointer(), { field_ptr!(_a0, inner) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.inner = __f);
        }
        {
            let __f = { (*_a0.upgrade().deref()).tag };
            self.with_mut(|__s| __s.tag = __f);
        }
    }
    fn move_assign(&self, _a0: Ptr<Container>) -> Ptr<Container> {
        ({
            let _o: Ptr<NoCopy> = field_ptr!(_a0, inner);
            NoCopyImpl::move_assign(&field_ptr!((*self), inner), _o)
        });
        field!((*self), tag).write({ { (*_a0.upgrade().deref()).tag } });
        return (*self).clone();
    }
}
pub trait ImmovableImpl {
    fn new(&self);
}
impl ImmovableImpl for Ptr<Immovable> {
    fn new(&self) {
        {
            let __f = 0;
            self.with_mut(|__s| __s.v = __f);
        }
    }
}
pub trait NoCopyImpl {
    fn new(&self, v: i32);
    fn move_from(&self, o: Ptr<NoCopy>);
    fn move_assign(&self, o: Ptr<NoCopy>) -> Ptr<NoCopy>;
}
impl NoCopyImpl for Ptr<NoCopy> {
    fn new(&self, mut v: i32) {
        {
            let __f = v;
            self.with_mut(|__s| __s.v = __f);
        }
    }
    fn move_from(&self, o: Ptr<NoCopy>) {
        {
            let __f = o.with(|__s| __s.v);
            self.with_mut(|__s| __s.v = __f);
        }
        field!(o, v).write(0);
    }
    fn move_assign(&self, o: Ptr<NoCopy>) -> Ptr<NoCopy> {
        field!((*self), v).write({ o.with(|__s| __s.v) });
        field!(o, v).write(0);
        return (*self).clone();
    }
}
pub trait PrivateCopyImpl {
    fn copy_assign(&self, _a0: Ptr<PrivateCopy>) -> Ptr<PrivateCopy> {
        unimplemented!()
    }
    fn new(&self);
    fn move_from(&self, o: Ptr<PrivateCopy>);
    fn move_assign(&self, o: Ptr<PrivateCopy>) -> Ptr<PrivateCopy>;
}
impl PrivateCopyImpl for Ptr<PrivateCopy> {
    fn new(&self) {
        {
            let __f = 0;
            self.with_mut(|__s| __s.v = __f);
        }
    }
    fn move_from(&self, o: Ptr<PrivateCopy>) {
        {
            let __f = o.with(|__s| __s.v);
            self.with_mut(|__s| __s.v = __f);
        }
        field!(o, v).write(0);
    }
    fn move_assign(&self, o: Ptr<PrivateCopy>) -> Ptr<PrivateCopy> {
        field!((*self), v).write({ o.with(|__s| __s.v) });
        field!(o, v).write(0);
        return (*self).clone();
    }
}
pub trait VecHolderImpl {
    fn move_from(&self, _a0: Ptr<VecHolder>);
    fn move_assign(&self, _a0: Ptr<VecHolder>) -> Ptr<VecHolder>;
}
impl VecHolderImpl for Ptr<VecHolder> {
    fn move_from(&self, _a0: Ptr<VecHolder>) {
        {
            let __f = field!(_a0, items).with_mut(std::mem::take);
            self.with_mut(|__s| __s.items = __f);
        }
    }
    fn move_assign(&self, _a0: Ptr<VecHolder>) -> Ptr<VecHolder> {
        field!((*self), items).with_mut(|__b0| {
            (*__b0) = field!(_a0, items).with_mut(std::mem::take);
        });
        return (*self).clone();
    }
}
pub fn __cpp2rust_init_globals() {}
