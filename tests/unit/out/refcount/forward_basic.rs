extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type Overload = u32;
pub const Overload_kLvalueOverload: Overload = 1;
pub const Overload_kRvalueOverload: Overload = 2;
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, ConstructibleFrom, DefaultInitializable, Default,
)]
#[constructible_from(i32, construct, value)]
#[byte_size(12)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Tracked {
    fn constructor(this: &Ptr<Self>, (o,): (LvalueRef<Const<Tracked>>,)) {
        let o = o.as_pointer();
        field!((*this), v).write(o.with(|__s| __s.v));
        field!((*this), copies).write((o.with(|__s| __s.copies) + 1));
        field!((*this), moves).write(o.with(|__s| __s.moves));
    }
}
impl CopyConstructible for Tracked {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Tracked {
    fn constructor(this: &Ptr<Self>, (o,): (RvalueRef<Tracked>,)) {
        let o = o.as_pointer();
        field!((*this), v).write(o.with(|__s| __s.v));
        field!((*this), copies).write(o.with(|__s| __s.copies));
        field!((*this), moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
impl MoveConstructible for Tracked {}
pub fn chosen_overload_0(_a0: Ptr<Tracked>) -> Overload {
    return Overload_kLvalueOverload;
}
pub fn chosen_overload_1(_a0: Ptr<Tracked>) -> Overload {
    return Overload_kRvalueOverload;
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    ConstructibleFrom,
    DefaultInitializable,
    Memberwise,
    Default,
)]
#[memberwise(copy_constructor, move_constructor)]
#[constructible_from(Tracked, construct_1, mut_ptr)]
#[constructible_from_move(Tracked, construct_2, ptr)]
#[byte_size(12)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(12)]
    pub t: Tracked,
}
pub fn forward_once_2(x: Ptr<Tracked>) -> Overload {
    return ({ chosen_overload_0((x).clone()) });
}
pub fn forward_once_3(x: Ptr<Tracked>) -> Overload {
    return ({ chosen_overload_1((x).clone()) });
}
pub fn forward_twice_4(x: Ptr<Tracked>) -> Overload {
    return ({ forward_once_2((x).clone()) });
}
pub fn forward_twice_5(x: Ptr<Tracked>) -> Overload {
    return ({ forward_once_3((x).clone()) });
}
pub fn forward_into_ctor_6(this: Ptr<Holder>, x: Ptr<Tracked>) {
    HolderImpl::construct_1(&this, (x).clone());
    return;
}
pub fn forward_into_ctor_7(this: Ptr<Holder>, x: Ptr<Tracked>) {
    HolderImpl::construct_2(&this, (x).clone());
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(lvalue, Tracked(7));
    assert!(
        ((({ forward_once_2(lvalue.as_pointer(),) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*lvalue.borrow()).v } == 7));
    assert!(
        ((({
            let _x: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct(&_x.as_pointer(), 8);
            forward_once_3(_x.as_pointer())
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    object!(relayed, Tracked(9));
    assert!(
        ((({ forward_twice_4(relayed.as_pointer(),) }) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*relayed.borrow()).v } == 9));
    assert!(
        ((({
            let _x: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct(&_x.as_pointer(), 10);
            forward_twice_5(_x.as_pointer())
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    object!(kept, Tracked(11));
    object!(from_lvalue, Holder, |from_lvalue| ({
        forward_into_ctor_6(Ptr::clone(from_lvalue), kept.as_pointer())
    }));
    assert!(({ (*from_lvalue.borrow()).t.v } == 11));
    assert!(({ (*from_lvalue.borrow()).t.copies } == 1));
    assert!(({ (*from_lvalue.borrow()).t.moves } == 0));
    assert!(({ (*kept.borrow()).v } == 11));
    object!(from_rvalue, Holder, |from_rvalue| ({
        let _x: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::construct(&_x.as_pointer(), 12);
        forward_into_ctor_7(Ptr::clone(from_rvalue), _x.as_pointer())
    }));
    assert!(({ (*from_rvalue.borrow()).t.v } == 12));
    assert!(({ (*from_rvalue.borrow()).t.copies } == 0));
    assert!(({ (*from_rvalue.borrow()).t.moves } == 1));
    return 0;
}
pub trait HolderImpl {
    fn construct_1(&self, x: Ptr<Tracked>);
    fn construct_2(&self, x: Ptr<Tracked>);
}
impl HolderImpl for Ptr<Holder> {
    fn construct_1(&self, x: Ptr<Tracked>) {
        <Tracked as ConstructibleFrom<(LvalueRef<Const<Tracked>>,)>>::constructor(
            &field_ptr!(self, t),
            (LvalueRef::bind((x).clone()),),
        );
    }
    fn construct_2(&self, x: Ptr<Tracked>) {
        <Tracked as ConstructibleFrom<(RvalueRef<Tracked>,)>>::constructor(
            &field_ptr!(self, t),
            (RvalueRef::bind((x).clone()),),
        );
    }
}
pub trait TrackedImpl {
    fn construct(&self, v: i32);
}
impl TrackedImpl for Ptr<Tracked> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
        field!((*self), copies).write(0);
        field!((*self), moves).write(0);
    }
}
pub fn __cpp2rust_init_globals() {}
