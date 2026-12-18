extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn get_0(v: LvalueRef<Const<V>>) -> i32 {
    let v = v.as_pointer();
    return v.with(|__s| __s.x);
}
pub fn operator_eq_1(a: LvalueRef<Const<V>>, b: LvalueRef<Const<V>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.x) } == { b.with(|__s| __s.x) });
}
pub fn scaled_2(v: LvalueRef<Const<V>>, mut k: i32) -> i32 {
    let v = v.as_pointer();
    return ({ v.with(|__s| __s.x) } * { k });
}
pub fn scaled_3(v: LvalueRef<Const<V>>, mut k: f64) -> f64 {
    let v = v.as_pointer();
    return ({ (v.with(|__s| __s.x) as f64) } * { k });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct V {
    #[offset(0)]
    pub x: i32,
}
operators!(
    V,
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_1(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn get_4(w: LvalueRef<Const<W_int_>>) -> i32 {
    let w = w.as_pointer();
    return w.with(|__s| __s.x);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct W_int_ {
    #[offset(0)]
    pub x: i32,
}
pub fn get_5(w: LvalueRef<Const<W_long_>>) -> i64 {
    let w = w.as_pointer();
    return w.with(|__s| __s.x);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct W_long_ {
    #[offset(0)]
    pub x: i64,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct D {
    #[offset(0)]
    pub x: i32,
}
pub fn declared_then_defined_6(d: LvalueRef<Const<D>>) -> i32 {
    let d = d.as_pointer();
    return (d.with(|__s| __s.x) + 1);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<V> = Rc::new(RefCell::new(V { x: 3 }));
    let b: Value<V> = Rc::new(RefCell::new(V { x: 3 }));
    let c: Value<V> = Rc::new(RefCell::new(V { x: 4 }));
    assert!((({ get_0(LvalueRef::bind(a.as_pointer()),) }) == 3));
    assert!(
        ({
            operator_eq_1(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_eq_1(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        }))
    );
    assert!((({ scaled_2(LvalueRef::bind(c.as_pointer()), 2,) }) == 8));
    assert!((({ scaled_3(LvalueRef::bind(c.as_pointer()), 1.5_f64,) }) == 6_f64));
    let wi: Value<W_int_> = Rc::new(RefCell::new(W_int_ { x: 5 }));
    let wl: Value<W_long_> = Rc::new(RefCell::new(W_long_ { x: 6_i64 }));
    assert!((({ get_4(LvalueRef::bind(wi.as_pointer()),) }) == 5));
    assert!((({ get_5(LvalueRef::bind(wl.as_pointer()),) }) == 6_i64));
    let d: Value<D> = Rc::new(RefCell::new(D { x: 7 }));
    assert!((({ declared_then_defined_6(LvalueRef::bind(d.as_pointer()),) }) == 8));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
