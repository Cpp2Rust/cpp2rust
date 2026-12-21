#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn square_0(mut x: i32) -> i32 {
    return (x * x);
}
pub fn twice_1(mut x: i32) -> i32 {
    return (2 * x);
}
pub fn call_ref_2(f: FnPtr<fn(i32) -> i32>, mut x: i32) -> i32 {
    return ({ f.call(x) });
}
pub fn call_deduced_3(f: FnPtr<fn(i32) -> i32>, mut x: i32) -> i32 {
    return ({ f.call(x) });
}
pub fn call_forwarded_4(f: FnPtr<fn(i32) -> i32>, mut x: i32) -> i32 {
    return ({ f.call(x) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub f: FnPtr<fn(i32) -> i32>,
}
impl Holder {
    pub fn run(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = self.as_pointer();
        return ({ this.with(|__s| __s.f.clone()).call(x) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ call_ref_2(FnPtr::<fn(i32) -> i32>::new(square_0), 3,) }) == 9));
    assert!((({ call_ref_2(FnPtr::<fn(i32) -> i32>::new(twice_1), 3,) }) == 6));
    let r: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(square_0);
    assert!((({ r.call(4,) }) == 16));
    assert!((({ call_ref_2((r).clone(), 5,) }) == 25));
    assert!((({ call_deduced_3(FnPtr::<fn(i32) -> i32>::new(twice_1), 7,) }) == 14));
    assert!((({ call_forwarded_4(FnPtr::<fn(i32) -> i32>::new(square_0), 6,) }) == 36));
    let h: Value<Holder> = Rc::new(RefCell::new(Holder {
        f: FnPtr::<fn(i32) -> i32>::new(twice_1),
    }));
    assert!((({ h.as_pointer().bind_lvalue_const().run(8,) }) == 16));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
