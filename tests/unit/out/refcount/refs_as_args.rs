#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn more_refs_0(x1: i32, x2: i32, r1: LvalueRef<i32>, r2: LvalueRef<Const<i32>>) {
    let r1 = r1.as_pointer();
    let r2 = r2.as_pointer();
    let x1: Value<i32> = Rc::new(RefCell::new(x1));
    let x2: Value<i32> = Rc::new(RefCell::new(x2));
    let rx1: Ptr<i32> = x1.as_pointer();
    let rx2: Ptr<i32> = x2.as_pointer();
    let mut pr1: Ptr<i32> = (r1).clone();
    let mut pr2: Ptr<i32> = (r2).clone();
    let rpr1: Ptr<i32> = (pr1).clone();
    let rpr2: Ptr<i32> = (pr2).clone();
    let r: Ptr<i32> = (r1).clone();
    {
        let __rhs = ({
            ({
                ({
                    ({ ({ ({ (1 + (rx1.read())) } + { (rx2.read()) }) } + { (pr1.read()) }) } + {
                        (pr2.read())
                    })
                } + { (rpr1.read()) })
            } + { (rpr2.read()) })
        } + { (r.read()) });
        rx2.with_mut(|__v| *__v = *__v + __rhs)
    };
    r1.write((rx2.read()));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Val {
    #[offset(0)]
    pub x: i32,
}
pub fn sum_1(mut a: Val, mut b: Val) -> i32 {
    return (a.x + b.x);
}
thread_local!(
    pub static stored_2: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
);
pub fn store_3(mut v: i32) {
    (*stored_2.with(Value::clone).borrow()).write((v + 1));
}
pub fn twice_4(a: LvalueRef<i32>, mut b: i32) -> i32 {
    let a = a.as_pointer();
    a.write((b * 2));
    return (a.read());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x1: Value<i32> = Rc::new(RefCell::new(1));
    let x2: Value<i32> = Rc::new(RefCell::new(2));
    ({
        more_refs_0(
            3,
            4,
            LvalueRef::bind(x1.as_pointer()),
            LvalueRef::bind(x2.as_pointer()),
        )
    });
    assert!(({ (((*x1.borrow()) + (*x2.borrow())) == 21) }));
    let v: Value<Val> = Rc::new(RefCell::new(Val { x: 5 }));
    let mut acc: i32 = ({ sum_1({ (*v.borrow()) }, { (*v.borrow()) }) });
    acc += ({ sum_1({ (*v.borrow()) }, { (*v.borrow()) }) });
    acc += ({ sum_1({ (*v.borrow()) }, { (*v.borrow()) }) });
    acc += ({ sum_1({ (*v.borrow()) }, { (*v.borrow()) }) });
    assert!((acc == 40));
    let y: Value<i32> = Rc::new(RefCell::new(1));
    stored_2.with(|rc| *rc.borrow_mut() = (y.as_pointer()));
    ({ store_3({ (*y.borrow()) }) });
    assert!(({ ((*y.borrow()) == 2) }));
    assert!(
        ({
            (({ twice_4(LvalueRef::bind(y.as_pointer()), { (*y.borrow()) }) }) == 4)
                && ((*y.borrow()) == 4)
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = stored_2.with(|_| ());
}
