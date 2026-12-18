extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn operator_eq_0(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return ({ x.with(|__s| __s.data_) } == { y.with(|__s| __s.data_) });
}
pub fn operator_lt_1(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return ({ x.with(|__s| __s.data_) } < { y.with(|__s| __s.data_) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise)]
#[memberwise(move_constructor)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    data_: i32,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>, mut data: i32) {
        field!(this, data_).write(data);
    }
}
operators!(
    S,
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_0(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            operator_lt_1(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, S::constructor_1(1));
    object!(b, S::constructor_1(2));
    object!(c, S::constructor_1(1));
    assert!(
        ({
            operator_eq_0(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        })
    );
    assert!(
        ({
            operator_lt_1(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_lt_1(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
