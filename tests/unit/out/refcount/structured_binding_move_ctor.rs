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
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, Default)]
#[byte_size(8)]
pub struct Movable {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Clone for Movable {
    fn clone(&self) -> Self {
        let __src: Value<Movable> = Rc::new(RefCell::new(Movable {
            x: self.x.clone(),
            y: self.y.clone(),
        }));
        let __v: Value<Movable> = Rc::new(RefCell::new(<Movable>::zero_init()));
        MovableImpl::copy_from(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(
    Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, MoveAssign, Default,
)]
#[byte_size(48)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub xs: Vec<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub ys: Vec<i32>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let m: Value<Movable> = Rc::new(RefCell::new({
        let __v: Value<Movable> = Rc::new(RefCell::new(<Movable>::zero_init()));
        MovableImpl::new(&__v.as_pointer(), { 3 }, { 4 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let __decomp_2: Value<Movable> = Rc::new(RefCell::new({
        let __v: Value<Movable> = Rc::new(RefCell::new(<Movable>::zero_init()));
        MovableImpl::move_from(&__v.as_pointer(), { m.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!((moves_1.with(|rc| *rc.borrow()) == 1));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    assert!(({ ({ (*__decomp_2.borrow()).x } == 3) }));
    assert!(({ ({ (*__decomp_2.borrow()).y } == 4) }));
    assert!(({ ({ (*m.borrow()).x } == 0) }));
    assert!(({ ({ (*m.borrow()).y } == 0) }));
    let h: Value<Holder> = Rc::new(RefCell::new(Holder {
        xs: Vec::from([1, 2, 3]),
        ys: Vec::from([4, 5]),
    }));
    let __decomp_3: Value<Holder> =
        Rc::new(RefCell::new(({ HolderImpl::extract(&h.as_pointer()) })));
    assert!(({ ((*__decomp_3.borrow()).xs.len() == 3_usize) }));
    assert!(({ ((*__decomp_3.borrow()).ys.len() == 2_usize) }));
    assert!(((elem!(field_ref!(__decomp_3.as_pointer(), xs).decay(), 2_usize).read()) == 3));
    assert!(((elem!(field_ref!(__decomp_3.as_pointer(), ys).decay(), 0_usize).read()) == 4));
    assert!(({ (*h.borrow()).xs.is_empty() }));
    assert!(({ (*h.borrow()).ys.is_empty() }));
    return 0;
}
pub trait HolderImpl {
    fn extract(&self) -> Holder;
    fn move_from(&self, _a0: Ptr<Holder>);
    fn move_assign(&self, _a0: Ptr<Holder>) -> Ptr<Holder>;
}
impl HolderImpl for Ptr<Holder> {
    fn extract(&self) -> Holder {
        return Holder {
            xs: field!((*self), xs).with_mut(std::mem::take),
            ys: field!((*self), ys).with_mut(std::mem::take),
        };
    }
    fn move_from(&self, _a0: Ptr<Holder>) {
        {
            let __f = field!(_a0, xs).with_mut(std::mem::take);
            self.with_mut(|__s| __s.xs = __f);
        }
        {
            let __f = field!(_a0, ys).with_mut(std::mem::take);
            self.with_mut(|__s| __s.ys = __f);
        }
    }
    fn move_assign(&self, _a0: Ptr<Holder>) -> Ptr<Holder> {
        field!((*self), xs).with_mut(|__b0| {
            (*__b0) = field!(_a0, xs).with_mut(std::mem::take);
        });
        field!((*self), ys).with_mut(|__b0| {
            (*__b0) = field!(_a0, ys).with_mut(std::mem::take);
        });
        return (*self).clone();
    }
}
pub trait MovableImpl {
    fn new(&self, x: i32, y: i32);
    fn copy_from(&self, other: Ptr<Movable>);
    fn move_from(&self, other: Ptr<Movable>);
}
impl MovableImpl for Ptr<Movable> {
    fn new(&self, mut x: i32, mut y: i32) {
        {
            let __f = x;
            self.with_mut(|__s| __s.x = __f);
        }
        {
            let __f = y;
            self.with_mut(|__s| __s.y = __f);
        }
    }
    fn copy_from(&self, other: Ptr<Movable>) {
        {
            let __f = other.with(|__s| __s.x);
            self.with_mut(|__s| __s.x = __f);
        }
        {
            let __f = other.with(|__s| __s.y);
            self.with_mut(|__s| __s.y = __f);
        }
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    fn move_from(&self, other: Ptr<Movable>) {
        {
            let __f = other.with(|__s| __s.x);
            self.with_mut(|__s| __s.x = __f);
        }
        {
            let __f = other.with(|__s| __s.y);
            self.with_mut(|__s| __s.y = __f);
        }
        field!(other, x).write(0);
        field!(other, y).write(0);
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
