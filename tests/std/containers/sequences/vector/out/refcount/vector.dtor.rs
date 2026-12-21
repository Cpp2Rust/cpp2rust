#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static destroyed_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Counted {
    #[offset(0)]
    pub v: i32,
}
impl Destructible for Counted {
    fn destroy(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        (*destroyed_0.with(Value::clone).borrow_mut()).postfix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub items: CxxVector<Counted>,
}
impl Holder {
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<Holder>) {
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
pub fn test_1() {
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        object!(v, (CxxVector<Counted>), |v| Constructor::construct(
            (v.clone()),
            ((3_usize),)
        ));
        assert!((destroyed_0.with(|rc| *rc.borrow()) == 0));
    }
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 3));
}
pub fn test_2() {
    {
        object!(h, (Holder), |h| {
            Constructor::construct((field_ptr!(h.clone(), items)), ((2_usize),));
        });
        destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    }
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 2));
}
pub fn test_3() {
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    let mut p: Ptr<CxxVector<Counted>> = {
        let __p = Ptr::alloc(<CxxVector<Counted>>::zero_init());
        Constructor::construct((__p.clone()), ((4_usize),));
        __p
    };
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 0));
    Destructible::destroy(((p).clone()).bind_lvalue());
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 4));
    libcc2rs::c_free(((p).to_any()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counted {
    fn construct(self: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        self.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<()> for Counted {
    fn construct(self: Ptr<Self>, __args: ()) {
        let () = __args;
        self.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    fn construct(self: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        self.write((*args.upgrade().deref()).clone());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = destroyed_0.with(|_| ());
}
