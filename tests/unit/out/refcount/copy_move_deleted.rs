extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Swappable, Default,
)]
#[byte_size(4)]
pub struct NoCopy {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<(i32,)> for NoCopy {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
    }
}
impl ConvertibleTo<NoCopy> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for NoCopy {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <NoCopy as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<NoCopy> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for NoCopy {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <NoCopy as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<NoCopy> for RvalueRef<i32> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for NoCopy {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<NoCopy>,)) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveConstructible for NoCopy {}
impl ConvertibleTo<NoCopy> for RvalueRef<NoCopy> {}
impl MoveAssignable for NoCopy {
    fn move_assign(this: Ptr<Self>, o: RvalueRef<NoCopy>) -> Ptr<NoCopy> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return (this).clone();
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Swappable)]
#[byte_size(4)]
pub struct PrivateCopy {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<()> for PrivateCopy {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, v).write(0);
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,)> for PrivateCopy {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<PrivateCopy>,)) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveConstructible for PrivateCopy {}
impl ConvertibleTo<PrivateCopy> for RvalueRef<PrivateCopy> {}
impl MoveAssignable for PrivateCopy {
    fn move_assign(this: Ptr<Self>, o: RvalueRef<PrivateCopy>) -> Ptr<PrivateCopy> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return (this).clone();
    }
}
impl Default for PrivateCopy {
    fn default() -> Self {
        {
            {
                let __v: Value<PrivateCopy> = Rc::new(RefCell::new(<PrivateCopy>::zero_init()));
                <PrivateCopy as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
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
impl ConstructibleFrom<()> for Immovable {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, v).write(0);
    }
}
impl Default for Immovable {
    fn default() -> Self {
        {
            {
                let __v: Value<Immovable> = Rc::new(RefCell::new(<Immovable>::zero_init()));
                <Immovable as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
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
    DefaultInitializable,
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
impl ConstructibleFrom<()> for VecHolder {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, items).write(Vec::new());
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
    object!(a, NoCopy, (i32,), (1,));
    object!(b, NoCopy, RvalueRef::bind(a.as_pointer()));
    assert!(({ (*b.borrow()).v } == 1) && ({ (*a.borrow()).v } == 0));
    assign!(a = RvalueRef(b));
    assert!(({ (*a.borrow()).v } == 1) && ({ (*b.borrow()).v } == 0));
    ({ bump_0((a.as_pointer())) });
    assert!(({ (*a.borrow()).v } == 2));
    object!(p, PrivateCopy);
    (*p.borrow_mut()).v = 3;
    object!(q, PrivateCopy, RvalueRef::bind(p.as_pointer()));
    assert!(({ (*q.borrow()).v } == 3) && ({ (*p.borrow()).v } == 0));
    assign!(p = RvalueRef(q));
    assert!(({ (*p.borrow()).v } == 3) && ({ (*q.borrow()).v } == 0));
    object!(im, Immovable);
    (*im.borrow_mut()).v = 4;
    ({ bump_ref_1(im.as_pointer()) });
    let mut pim: Ptr<Immovable> = (im.as_pointer());
    assert!((pim.with(|__s| __s.v) == 5));
    let c: Value<Container> = Rc::new(RefCell::new(Container {
        inner: {
            let __v: Value<NoCopy> = Rc::new(RefCell::new(<NoCopy>::zero_init()));
            <NoCopy as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (6,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        tag: 7,
    }));
    object!(d, Container, RvalueRef::bind(c.as_pointer()));
    assert!(
        (({ (*d.borrow()).inner.v } == 6) && ({ (*d.borrow()).tag } == 7))
            && ({ (*c.borrow()).inner.v } == 0)
    );
    object!(h, VecHolder);
    object!(h2, VecHolder, RvalueRef::bind(h.as_pointer()));
    assert!(({ ((*h2.borrow()).items.len() == 0_usize) }));
    return 0;
}
impl CopyAssignable for PrivateCopy {
    fn copy_assign(this: Ptr<Self>, _: LvalueRef<Const<Self>>) -> Ptr<Self> {
        unreachable!("PrivateCopy::copy_assign is never defined")
    }
}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for PrivateCopy {
    fn constructor(this: Ptr<Self>, _: (LvalueRef<Const<Self>>,)) {
        unreachable!("PrivateCopy::copy_constructor is never defined")
    }
}
impl CopyConstructible for PrivateCopy {}
pub fn __cpp2rust_init_globals() {}
