extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(CppRecord, DefaultInitializable, Swappable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRef<NoCopy >)]
#[byte_size(4)]
pub struct NoCopy {
    #[offset(0)]
    pub v: i32,
}
impl NoCopy {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<NoCopy>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveAssignable for NoCopy {
    fn move_assign(this: Ptr<Self>, o: RvalueRef<NoCopy>) -> Ptr<NoCopy> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return (this).clone();
    }
}
impl IsNothrowMoveConstructible for NoCopy {
    type Type = FalseType;
}
impl IsCopyConstructible for NoCopy {
    type Type = FalseType;
}
#[derive(CppRecord, Destructible, Swappable, Constructors)]
#[constructor(constructor_2)]
#[constructor(constructor_3, RvalueRef<PrivateCopy >)]
#[byte_size(4)]
pub struct PrivateCopy {
    #[offset(0)]
    pub v: i32,
}
impl PrivateCopy {
    pub fn constructor_2(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<PrivateCopy>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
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
        { PrivateCopy { v: 0 } }
    }
}
impl IsNothrowMoveConstructible for PrivateCopy {
    type Type = FalseType;
}
impl IsCopyConstructible for PrivateCopy {
    type Type = FalseType;
}
#[derive(CppRecord, Destructible, Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Immovable {
    #[offset(0)]
    pub v: i32,
}
impl Immovable {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Immovable {
    fn default() -> Self {
        { Immovable { v: 0 } }
    }
}
impl IsNothrowMoveConstructible for Immovable {
    type Type = FalseType;
}
impl IsCopyConstructible for Immovable {
    type Type = FalseType;
}
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[byte_size(8)]
pub struct Container {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: NoCopy,
    #[offset(4)]
    pub tag: i32,
}
impl Container {}
impl IsNothrowMoveConstructible for Container {
    type Type = FalseType;
}
impl IsCopyConstructible for Container {
    type Type = FalseType;
}
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct VecHolder {
    #[offset(0)]
    #[byte_size(24)]
    pub items: CxxVector<NoCopy>,
}
impl VecHolder {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, items)));
    }
}
impl IsNothrowMoveConstructible for VecHolder {
    type Type = TrueType;
}
impl IsCopyConstructible for VecHolder {
    type Type = FalseType;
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
    object!(a, NoCopy::constructor_1(1));
    object!(b, NoCopy::constructor_3(RvalueRef::bind(a.as_pointer())));
    assert!(({ (*b.borrow()).v } == 1) && ({ (*a.borrow()).v } == 0));
    assign!(a = RvalueRef(b));
    assert!(({ (*a.borrow()).v } == 1) && ({ (*b.borrow()).v } == 0));
    ({ bump_0((a.as_pointer())) });
    assert!(({ (*a.borrow()).v } == 2));
    let p: Value<PrivateCopy> = Rc::new(RefCell::new(<PrivateCopy>::default()));
    (*p.borrow_mut()).v = 3;
    object!(
        q,
        PrivateCopy::constructor_3(RvalueRef::bind(p.as_pointer()))
    );
    assert!(({ (*q.borrow()).v } == 3) && ({ (*p.borrow()).v } == 0));
    assign!(p = RvalueRef(q));
    assert!(({ (*p.borrow()).v } == 3) && ({ (*q.borrow()).v } == 0));
    let im: Value<Immovable> = Rc::new(RefCell::new(<Immovable>::default()));
    (*im.borrow_mut()).v = 4;
    ({ bump_ref_1(im.as_pointer()) });
    let mut pim: Ptr<Immovable> = (im.as_pointer());
    assert!((pim.with(|__s| __s.v) == 5));
    object!(c, Container, |c| {
        NoCopy::constructor_1(field_ptr!(c.clone(), inner), 6);
        (field_ptr!(c.clone(), tag)).write(7);
    });
    object!(d, Container, |d| {
        <Container as MoveConstructible>::move_constructor(
            d.clone(),
            RvalueRef::bind(c.as_pointer()),
        )
    });
    assert!(
        (({ (*d.borrow()).inner.v } == 6) && ({ (*d.borrow()).tag } == 7))
            && ({ (*c.borrow()).inner.v } == 0)
    );
    object!(h, VecHolder::constructor_1());
    object!(h2, VecHolder, |h2| {
        <VecHolder as MoveConstructible>::move_constructor(
            h2.clone(),
            RvalueRef::bind(h.as_pointer()),
        )
    });
    assert!((CxxVector::size((field_ptr!(h2.as_pointer(), items)).bind_lvalue_const()) == 0_usize));
    return 0;
}
impl CopyAssignable for PrivateCopy {
    fn copy_assign(this: Ptr<Self>, _: LvalueRef<Const<Self>>) -> Ptr<Self> {
        unreachable!("PrivateCopy::copy_assign is never defined")
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for PrivateCopy {
    fn constructor(this: Ptr<Self>, _: (LvalueRef<Const<Self>>,)) {
        unreachable!("PrivateCopy::copy_constructor is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
