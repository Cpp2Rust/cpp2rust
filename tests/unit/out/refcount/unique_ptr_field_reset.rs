#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Data {
    #[offset(0)]
    pub v: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub data: Option<Value<Data>>,
    #[offset(8)]
    pub n: i32,
}
impl Holder {
    pub fn set(self: LvalueRef<Self>, mut p: Ptr<Data>) {
        let this = self.as_pointer();
        (field_ptr!(this, data)).write((p).to_owned_opt());
    }
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        field!(self, data)
            .write(field!(_a0, data).with_mut(|__v: &mut Option<Value<Data>>| __v.take()));
        field!(self, n).write({ (*_a0.upgrade().deref()).n });
    }
    pub fn constructor_1(self: Ptr<Self>) {
        field!(self, data).write(None);
        field!(self, n).write(0_i32);
    }
}
thread_local!(
    pub static trace_0: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn pick_holder_1(mut h: Ptr<Holder>) -> Ptr<Holder> {
    trace_0.with(|rc| *rc.borrow_mut() = ((trace_0.with(|rc| *rc.borrow()) * 10) + 1));
    return h;
}
pub fn make_data_2(mut v: i32) -> Ptr<Data> {
    trace_0.with(|rc| *rc.borrow_mut() = ((trace_0.with(|rc| *rc.borrow()) * 10) + 2));
    return Ptr::alloc(Data { v: v });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(h, Holder::constructor_1());
    (*h.borrow_mut()).n = 1;
    let mut hp: Ptr<Holder> = (h.as_pointer());
    (field_ptr!(hp, data)).write((Ptr::alloc(Data { v: 3 })).to_owned_opt());
    assert!(
        (({ (*h.borrow()).data.clone() })
            .as_pointer()
            .with(|__s| __s.v)
            == 3)
    );
    ({ h.as_pointer().bind_lvalue().set(Ptr::alloc(Data { v: 4 })) });
    assert!(
        ((hp.with(|__s| __s.data.clone()))
            .as_pointer()
            .with(|__s| __s.v)
            == 4)
    );
    {
        let __rhs = hp.with(|__s| __s.n);
        field!((hp.with(|__s| __s.data.clone())).as_pointer(), v)
            .with_mut(|__v| *__v = *__v + __rhs)
    };
    assert!(
        (({ (*h.borrow()).data.clone() })
            .as_pointer()
            .with(|__s| __s.v)
            == 5)
    );
    (field_ptr!(({ pick_holder_1((hp).clone(),) }), data))
        .write(({ make_data_2(6) }).to_owned_opt());
    assert!(
        ((trace_0.with(|rc| *rc.borrow()) == 12)
            && (({ (*h.borrow()).data.clone() })
                .as_pointer()
                .with(|__s| __s.v)
                == 6))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = trace_0.with(|_| ());
}
