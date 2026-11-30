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
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Default,
)]
#[byte_size(8)]
pub struct Counted {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl CopyConstructible for Counted {
    fn copy_constructor(this: &Ptr<Self>, other: Ptr<Counted>) {
        field!((*this), x).write((other.with(|__s| __s.x) * 2));
        field!((*this), y).write((other.with(|__s| __s.y) * 2));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for Counted {
    fn copy_assign(this: &Ptr<Self>, _a0: Ptr<Counted>) -> Ptr<Counted> {
        field!((*this), x).write(_a0.with(|__s| __s.x));
        field!((*this), y).write(_a0.with(|__s| __s.y));
        return (*this).clone();
    }
}
impl Clone for Counted {
    fn clone(&self) -> Self {
        let __src: Value<Counted> = Rc::new(RefCell::new(Counted {
            x: self.x.clone(),
            y: self.y.clone(),
        }));
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
pub fn make_counted_1() -> Counted {
    return {
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        CountedImpl::construct(&__v.as_pointer(), { 5 }, { 6 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Counted> = Rc::new(RefCell::new({
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        CountedImpl::construct(&__v.as_pointer(), { 1 }, { 2 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let __decomp_2: Value<Counted> = Rc::new(RefCell::new({
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), { s.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!((copies_0.with(|rc| *rc.borrow()) == 1));
    assert!(({ (*__decomp_2.borrow()).x } == 2));
    assert!(({ (*__decomp_2.borrow()).y } == 4));
    let __decomp_3: Ptr<Counted> = s.as_pointer();
    assert!((copies_0.with(|rc| *rc.borrow()) == 1));
    assert!((__decomp_3.with(|__s| __s.x) == 1));
    assert!((__decomp_3.with(|__s| __s.y) == 2));
    let __decomp_4: Ptr<Counted> = s.as_pointer();
    assert!((copies_0.with(|rc| *rc.borrow()) == 1));
    assert!((__decomp_4.with(|__s| __s.x) == 1));
    let __decomp_5: Value<Counted> = Rc::new(RefCell::new(({ make_counted_1() })));
    assert!((copies_0.with(|rc| *rc.borrow()) == 1));
    assert!(({ (*__decomp_5.borrow()).x } == 5));
    assert!(({ (*__decomp_5.borrow()).y } == 6));
    return 0;
}
pub trait CountedImpl {
    fn construct(&self, x: i32, y: i32);
}
impl CountedImpl for Ptr<Counted> {
    fn construct(&self, mut x: i32, mut y: i32) {
        field!((*self), x).write(x);
        field!((*self), y).write(y);
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
}
