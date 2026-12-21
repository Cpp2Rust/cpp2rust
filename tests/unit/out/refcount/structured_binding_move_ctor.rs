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
    pub static copies_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct Movable {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Movable {
    pub fn constructor_1(self: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(self, x).write(x);
        field!(self, y).write(y);
    }
    pub fn constructor_2(self: Ptr<Self>, other: LvalueRef<Const<Movable>>) {
        let other = other.as_pointer();
        field!(self, x).write(other.with(|__s| __s.x));
        field!(self, y).write(other.with(|__s| __s.y));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(self: Ptr<Self>, other: RvalueRef<Movable>) {
        let other = other.as_pointer();
        field!(self, x).write(other.with(|__s| __s.x));
        field!(self, y).write(other.with(|__s| __s.y));
        field!(other, x).write(0);
        field!(other, y).write(0);
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub xs: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub ys: CxxVector<i32>,
}
impl Holder {
    pub fn extract(self: RvalueRef<Self>, __return: Ptr<Holder>) {
        let this = self.as_pointer();
        {
            Constructor::construct(
                (field_ptr!(__return.clone(), xs)),
                ((field_ptr!(this, xs)).bind_rvalue(),),
            );
            Constructor::construct(
                (field_ptr!(__return.clone(), ys)),
                ((field_ptr!(this, ys)).bind_rvalue(),),
            );
        };
        return;
    }
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(self, xs)),
            ((field_ptr!(_a0, xs)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(self, ys)),
            ((field_ptr!(_a0, ys)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(self: Ptr<Self>) {
        Constructor::construct((field_ptr!(self, xs)), ());
        Constructor::construct((field_ptr!(self, ys)), ());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(m, Movable::constructor_1(3, 4));
    object!(
        __decomp_2,
        Movable::constructor_3(RvalueRef::bind(m.as_pointer()))
    );
    assert!((moves_1.with(|rc| *rc.borrow()) == 1));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    assert!(({ (*__decomp_2.borrow()).x } == 3));
    assert!(({ (*__decomp_2.borrow()).y } == 4));
    assert!(({ (*m.borrow()).x } == 0));
    assert!(({ (*m.borrow()).y } == 0));
    object!(h, (Holder), |h| {
        Constructor::construct(
            (field_ptr!(h.clone(), xs)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])))).decay()),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
        Constructor::construct(
            (field_ptr!(h.clone(), ys)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5])))).decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    object!(__decomp_3, (Holder), |__decomp_3| ({
        h.as_pointer().bind_rvalue().extract(__decomp_3.clone())
    }));
    assert!(
        (CxxVector::size((field_ptr!(__decomp_3.as_pointer(), xs)).bind_lvalue_const()) == 3_usize)
    );
    assert!(
        (CxxVector::size((field_ptr!(__decomp_3.as_pointer(), ys)).bind_lvalue_const()) == 2_usize)
    );
    assert!(
        ((CxxVector::element(
            (field_ptr!(__decomp_3.as_pointer(), xs)).bind_lvalue(),
            (2_usize)
        )
        .read())
            == 3)
    );
    assert!(
        ((CxxVector::element(
            (field_ptr!(__decomp_3.as_pointer(), ys)).bind_lvalue(),
            (0_usize)
        )
        .read())
            == 4)
    );
    assert!((CxxVector::empty((field_ptr!(h.as_pointer(), xs)).bind_lvalue_const())));
    assert!((CxxVector::empty((field_ptr!(h.as_pointer(), ys)).bind_lvalue_const())));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
