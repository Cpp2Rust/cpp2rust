#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct NoCopy {
    #[offset(0)]
    pub v: i32,
}
impl NoCopy {
    pub fn constructor_1(self: Ptr<Self>, mut v: i32) {
        field!(self, v).write(v);
    }
    pub fn constructor_3(self: Ptr<Self>, o: RvalueRef<NoCopy>) {
        let o = o.as_pointer();
        field!(self, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveAssignable for NoCopy {
    fn move_assign(self: LvalueRef<Self>, o: RvalueRef<NoCopy>) -> LvalueRef<NoCopy> {
        let this = self.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct PrivateCopy {
    #[offset(0)]
    pub v: i32,
}
impl PrivateCopy {
    pub fn constructor_2(self: Ptr<Self>) {
        self.write(<Self as Default>::default());
    }
    pub fn constructor_3(self: Ptr<Self>, o: RvalueRef<PrivateCopy>) {
        let o = o.as_pointer();
        field!(self, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveAssignable for PrivateCopy {
    fn move_assign(self: LvalueRef<Self>, o: RvalueRef<PrivateCopy>) -> LvalueRef<PrivateCopy> {
        let this = self.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return LvalueRef::bind((this).clone());
    }
}
impl Default for PrivateCopy {
    fn default() -> Self {
        { PrivateCopy { v: 0 } }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Immovable {
    #[offset(0)]
    pub v: i32,
}
impl Immovable {
    pub fn constructor_1(self: Ptr<Self>) {
        self.write(<Self as Default>::default());
    }
}
impl Default for Immovable {
    fn default() -> Self {
        { Immovable { v: 0 } }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Container {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: NoCopy,
    #[offset(4)]
    pub tag: i32,
}
impl Container {
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<Container>) {
        let _a0 = _a0.as_pointer();
        NoCopy::constructor_3(
            field_ptr!(self, inner),
            RvalueRef::bind(field_ptr!(_a0, inner)),
        );
        field!(self, tag).write({ (*_a0.upgrade().deref()).tag });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct VecHolder {
    #[offset(0)]
    #[byte_size(24)]
    pub items: CxxVector<NoCopy>,
}
impl VecHolder {
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<VecHolder>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(self, items)),
            ((field_ptr!(_a0, items)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(self: Ptr<Self>) {
        Constructor::construct((field_ptr!(self, items)), ());
    }
}
pub fn bump_0(mut p: Ptr<NoCopy>) {
    field!(p, v).with_mut(|__v| __v.postfix_inc());
}
pub fn bump_ref_1(r: LvalueRef<Immovable>) {
    let r = r.as_pointer();
    field!(r, v).with_mut(|__v| __v.postfix_inc());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, NoCopy::constructor_1(1));
    object!(b, NoCopy::constructor_3(RvalueRef::bind(a.as_pointer())));
    assert!((({ (*b.borrow()).v } == 1) && ({ (*a.borrow()).v } == 0)));
    assign!(a = RvalueRef(b));
    assert!((({ (*a.borrow()).v } == 1) && ({ (*b.borrow()).v } == 0)));
    ({ bump_0((a.as_pointer())) });
    assert!(({ (*a.borrow()).v } == 2));
    let p: Value<PrivateCopy> = Rc::new(RefCell::new(<PrivateCopy>::default()));
    (*p.borrow_mut()).v = 3;
    object!(
        q,
        PrivateCopy::constructor_3(RvalueRef::bind(p.as_pointer()))
    );
    assert!((({ (*q.borrow()).v } == 3) && ({ (*p.borrow()).v } == 0)));
    assign!(p = RvalueRef(q));
    assert!((({ (*p.borrow()).v } == 3) && ({ (*q.borrow()).v } == 0)));
    let im: Value<Immovable> = Rc::new(RefCell::new(<Immovable>::default()));
    (*im.borrow_mut()).v = 4;
    ({ bump_ref_1(LvalueRef::bind(im.as_pointer())) });
    let mut pim: Ptr<Immovable> = (im.as_pointer());
    assert!((pim.with(|__s| __s.v) == 5));
    object!(c, (Container), |c| {
        NoCopy::constructor_1(field_ptr!(c.clone(), inner), 6);
        (field_ptr!(c.clone(), tag)).write(7);
    });
    object!(d, Container::constructor_3(RvalueRef::bind(c.as_pointer())));
    assert!(
        ((({ (*d.borrow()).inner.v } == 6) && ({ (*d.borrow()).tag } == 7))
            && ({ (*c.borrow()).inner.v } == 0))
    );
    object!(h, VecHolder::constructor_1());
    object!(
        h2,
        VecHolder::constructor_3(RvalueRef::bind(h.as_pointer()))
    );
    assert!((CxxVector::size((field_ptr!(h2.as_pointer(), items)).bind_lvalue_const()) == 0_usize));
    return 0;
}
impl CopyAssignable for PrivateCopy {
    fn copy_assign(self: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("PrivateCopy::copy_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
