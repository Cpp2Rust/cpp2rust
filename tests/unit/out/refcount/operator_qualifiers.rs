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
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn operator_add_1(self: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) + a);
    }
    pub fn operator_add_2(self: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.v) + a) + 1);
    }
    pub fn operator_add_3(self: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.v) + a) + 2);
    }
    pub fn operator_sub_4(self: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) - a);
    }
    pub fn operator_sub_5(self: RvalueRef<Self>, mut a: i32) -> i32 {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.v) - a) - 1);
    }
    pub fn operator_mul_6(self: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) * a);
    }
    pub fn operator_mul_7(self: RvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.v) * a) * 2);
    }
    pub fn operator_index_8(self: LvalueRef<Self>, mut i: i32) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) + i);
    }
    pub fn operator_index_9(self: LvalueRef<Const<Self>>, mut i: i32) -> i32 {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.v) + i) + 100);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 10 }));
    let cs: Value<S> = Rc::new(RefCell::new(S { v: 10 }));
    let vs: Value<S> = Rc::new(RefCell::new(S { v: 10 }));
    assert!((({ s.as_pointer().bind_lvalue().operator_add_1(1,) }) == 11));
    assert!((({ cs.as_pointer().bind_lvalue_const().operator_add_2(1,) }) == 12));
    assert!((({ vs.as_pointer().bind_lvalue().operator_add_3(1,) }) == 13));
    assert!((({ s.as_pointer().bind_lvalue().operator_sub_4(1,) }) == 9));
    {
        temporary!(__tmp_0: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                (temporary!(__tmp_0 = Rc::new(RefCell::new(S { v: 10 }))))
                    .bind_rvalue()
                    .operator_sub_5(1)
            }) == 8)
        )
    };
    assert!((({ s.as_pointer().bind_lvalue_const().operator_mul_6(3,) }) == 30));
    assert!((({ cs.as_pointer().bind_lvalue_const().operator_mul_6(3,) }) == 30));
    {
        temporary!(__tmp_1: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                (temporary!(__tmp_1 = Rc::new(RefCell::new(S { v: 10 }))))
                    .bind_rvalue_const()
                    .operator_mul_7(3)
            }) == 60)
        )
    };
    assert!((({ s.as_pointer().bind_lvalue().operator_index_8(2,) }) == 12));
    assert!((({ cs.as_pointer().bind_lvalue_const().operator_index_9(2,) }) == 112));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
