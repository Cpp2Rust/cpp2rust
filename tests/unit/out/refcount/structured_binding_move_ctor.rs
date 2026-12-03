extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default, Conversions,
)]
#[conversions(copy, move)]
#[constructor(value(i32), value(i32))]
#[byte_size(8)]
pub struct Movable {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl ConstructibleFrom<(i32, i32)> for Movable {
    fn constructor(this: Ptr<Self>, (mut x, mut y): (i32, i32)) {
        field!(this, x).write(x);
        field!(this, y).write(y);
    }
}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Movable {
    fn constructor(this: Ptr<Self>, (other,): (LvalueRef<Const<Movable>>,)) {
        let other = other.as_pointer();
        field!(this, x).write(other.with(|__s| __s.x));
        field!(this, y).write(other.with(|__s| __s.y));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyConstructible for Movable {}
impl ConvertibleTo<Movable> for LvalueRef<Const<Movable>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Movable {
    fn constructor(this: Ptr<Self>, (other,): (RvalueRef<Movable>,)) {
        let other = other.as_pointer();
        field!(this, x).write(other.with(|__s| __s.x));
        field!(this, y).write(other.with(|__s| __s.y));
        field!(other, x).write(0);
        field!(other, y).write(0);
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl MoveConstructible for Movable {}
impl ConvertibleTo<Movable> for RvalueRef<Movable> {}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    CopyConstructible,
    Swappable,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[byte_size(48)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub xs: Vec<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub ys: Vec<i32>,
}
impl Holder {
    pub fn extract(this: Ptr<Self>, __return: Ptr<Holder>) {
        __return.write(Holder {
            xs: field!(this, xs).with_mut(std::mem::take),
            ys: field!(this, ys).with_mut(std::mem::take),
        });
        return;
    }
}
impl ConstructibleFrom<()> for Holder {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, xs).write(Vec::new());
        field!(this, ys).write(Vec::new());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(m, Movable, (i32, i32,), (3, 4,));
    let __decomp_2: Value<Movable> = Rc::new(RefCell::new({
        let __v: Value<Movable> = Rc::new(RefCell::new(<Movable>::zero_init()));
        ConvertibleTo::convert(<RvalueRef<Movable>>::bind(m.as_pointer()), __v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!((moves_1.with(|rc| *rc.borrow()) == 1));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    assert!(({ (*__decomp_2.borrow()).x } == 3));
    assert!(({ (*__decomp_2.borrow()).y } == 4));
    assert!(({ (*m.borrow()).x } == 0));
    assert!(({ (*m.borrow()).y } == 0));
    let h: Value<Holder> = Rc::new(RefCell::new(Holder {
        xs: Vec::from([1, 2, 3]),
        ys: Vec::from([4, 5]),
    }));
    let __decomp_3: Value<Holder> = Rc::new(RefCell::new({
        let __v: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
        ({ Holder::extract(h.as_pointer(), Ptr::clone(&__v.as_pointer())) });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(({ ((*__decomp_3.borrow()).xs.len() == 3_usize) }));
    assert!(({ ((*__decomp_3.borrow()).ys.len() == 2_usize) }));
    assert!(((elem!(field_ref!(__decomp_3.as_pointer(), xs).decay(), 2_usize).read()) == 3));
    assert!(((elem!(field_ref!(__decomp_3.as_pointer(), ys).decay(), 0_usize).read()) == 4));
    assert!(({ (*h.borrow()).xs.is_empty() }));
    assert!(({ (*h.borrow()).ys.is_empty() }));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
