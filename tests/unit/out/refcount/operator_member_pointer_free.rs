extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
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
impl Default for S {
    fn default() -> Self {
        {
            S {
                data: (0..3).map(|_| 0_i32).collect::<Box<[i32]>>(),
                inner: <Inner>::default(),
            }
        }
    }
}
pub fn operator_deref_0(s: Ptr<S>) -> Ptr<Inner> {
    return field_ptr!(s, inner);
}
pub fn operator_addr_1(s: Ptr<S>) -> Ptr<i32> {
    return (array_field_ptr!(s, data).offset((0) as isize));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S {
        data: Box::new([1, 2, 3]),
        inner: Inner { x: 9 },
    }));
    assert!((({ operator_deref_0(s.as_pointer(),) }).with(|__s| (__s).x) == 9));
    field!(({ operator_deref_0(s.as_pointer(),) }), x).write(10);
    assert!(({ (*s.borrow()).inner.x } == 10));
    let mut p: Ptr<i32> = ({ operator_addr_1(s.as_pointer()) });
    assert!(((p.read()) == 1));
    p.write(5);
    assert!(((array_elem!(s.as_pointer(), data, 0).read()) == 5));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
