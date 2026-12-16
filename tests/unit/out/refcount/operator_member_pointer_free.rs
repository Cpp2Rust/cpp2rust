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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct S {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(3)]
    pub data: Box<[i32]>,
    #[offset(12)]
    #[byte_size(4)]
    pub inner: Inner,
}
operators!(
    S,
    indirection = |__lhs: LvalueRef<S>| -> LvalueRef<Inner> {
        (LvalueRef::bind(({ operator_deref_0(LvalueRef::bind((__lhs).clone())) }).as_pointer()))
    },
);
operators!(
    S,
    address_of = |__lhs: LvalueRef<S>| -> Ptr<i32> {
        ({ operator_addr_1(LvalueRef::bind((__lhs).clone())) })
    },
);
pub fn operator_deref_0(s: LvalueRef<S>) -> LvalueRef<Inner> {
    let s = s.as_pointer();
    return LvalueRef::bind(field_ptr!(s, inner));
}
pub fn operator_addr_1(s: LvalueRef<S>) -> Ptr<i32> {
    let s = s.as_pointer();
    return (array_field_ptr!(s, data).offset((0) as isize));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S {
        data: Box::<[_]>::from([1, 2, 3]),
        inner: Inner { x: 9 },
    }));
    assert!(
        (({ operator_deref_0(LvalueRef::bind(s.as_pointer()),) })
            .as_pointer()
            .with(|__s| (__s).x)
            == 9)
    );
    field!(
        ({ operator_deref_0(LvalueRef::bind(s.as_pointer()),) }).as_pointer(),
        x
    )
    .write(10);
    assert!(({ (*s.borrow()).inner.x } == 10));
    let mut p: Ptr<i32> = ({ operator_addr_1(LvalueRef::bind(s.as_pointer())) });
    assert!(((p.read()) == 1));
    p.write(5);
    assert!(((array_elem!(s.as_pointer(), data, 0).read()) == 5));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
