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
    pub v: u32,
}
impl S {
    pub fn operator_assign_1(self: LvalueRef<Self>, mut n: u32) -> LvalueRef<S> {
        let this = self.as_pointer();
        field!(this, v).write(n);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign(self: LvalueRef<Self>, o: LvalueRef<Const<S>>) -> LvalueRef<S> {
        let this = self.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write({ (this.with(|__s| __s.v)).wrapping_add(o.with(|__s| __s.v)) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(self: LvalueRef<Self>, o: LvalueRef<Const<S>>) -> LvalueRef<S> {
        let this = self.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write({ (this.with(|__s| __s.v)).wrapping_sub(o.with(|__s| __s.v)) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_mul_assign(self: LvalueRef<Self>, o: LvalueRef<Const<S>>) -> LvalueRef<S> {
        let this = self.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write({ (this.with(|__s| __s.v)).wrapping_mul(o.with(|__s| __s.v)) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_div_assign(self: LvalueRef<Self>, o: LvalueRef<Const<S>>) -> LvalueRef<S> {
        let this = self.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write({ (this.with(|__s| __s.v)).wrapping_div(o.with(|__s| __s.v)) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_rem_assign(self: LvalueRef<Self>, o: LvalueRef<Const<S>>) -> LvalueRef<S> {
        let this = self.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write({ (this.with(|__s| __s.v)).wrapping_rem(o.with(|__s| __s.v)) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_bitand_assign(self: LvalueRef<Self>, o: LvalueRef<Const<S>>) -> LvalueRef<S> {
        let this = self.as_pointer();
        let o = o.as_pointer();
        {
            let __rhs = o.with(|__s| __s.v);
            field!(this, v).with_mut(|__v| *__v = *__v & __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_bitor_assign(self: LvalueRef<Self>, o: LvalueRef<Const<S>>) -> LvalueRef<S> {
        let this = self.as_pointer();
        let o = o.as_pointer();
        {
            let __rhs = o.with(|__s| __s.v);
            field!(this, v).with_mut(|__v| *__v = *__v | __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_bitxor_assign(self: LvalueRef<Self>, o: LvalueRef<Const<S>>) -> LvalueRef<S> {
        let this = self.as_pointer();
        let o = o.as_pointer();
        {
            let __rhs = o.with(|__s| __s.v);
            field!(this, v).with_mut(|__v| *__v = *__v ^ __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shl_assign(self: LvalueRef<Self>, mut n: i32) -> LvalueRef<S> {
        let this = self.as_pointer();
        {
            field!(this, v).with_mut(|__v| *__v = *__v << n)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shr_assign(self: LvalueRef<Self>, mut n: i32) -> LvalueRef<S> {
        let this = self.as_pointer();
        {
            field!(this, v).with_mut(|__v| *__v = *__v >> n)
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 6_u32 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 4_u32 }));
    a.as_pointer()
        .bind_lvalue()
        .operator_add_assign(LvalueRef::bind(b.as_pointer()));
    assert!(({ (*a.borrow()).v } == 10_u32));
    a.as_pointer()
        .bind_lvalue()
        .operator_sub_assign(LvalueRef::bind(b.as_pointer()));
    assert!(({ (*a.borrow()).v } == 6_u32));
    a.as_pointer()
        .bind_lvalue()
        .operator_mul_assign(LvalueRef::bind(b.as_pointer()));
    assert!(({ (*a.borrow()).v } == 24_u32));
    a.as_pointer()
        .bind_lvalue()
        .operator_div_assign(LvalueRef::bind(b.as_pointer()));
    assert!(({ (*a.borrow()).v } == 6_u32));
    a.as_pointer()
        .bind_lvalue()
        .operator_rem_assign(LvalueRef::bind(b.as_pointer()));
    assert!(({ (*a.borrow()).v } == 2_u32));
    a.as_pointer()
        .bind_lvalue()
        .operator_bitor_assign(LvalueRef::bind(b.as_pointer()));
    assert!(({ (*a.borrow()).v } == 6_u32));
    a.as_pointer()
        .bind_lvalue()
        .operator_bitand_assign(LvalueRef::bind(b.as_pointer()));
    assert!(({ (*a.borrow()).v } == 4_u32));
    a.as_pointer()
        .bind_lvalue()
        .operator_bitxor_assign(LvalueRef::bind(b.as_pointer()));
    assert!(({ (*a.borrow()).v } == 0_u32));
    a.as_pointer().bind_lvalue().operator_assign_1(3_u32);
    assert!(({ (*a.borrow()).v } == 3_u32));
    a.as_pointer().bind_lvalue().operator_shl_assign(2);
    assert!(({ (*a.borrow()).v } == 12_u32));
    a.as_pointer().bind_lvalue().operator_shr_assign(1);
    assert!(({ (*a.borrow()).v } == 6_u32));
    (({
        a.as_pointer()
            .bind_lvalue()
            .operator_add_assign(LvalueRef::bind(b.as_pointer()))
    })
    .as_pointer())
    .bind_lvalue()
    .operator_add_assign(LvalueRef::bind(b.as_pointer()));
    assert!(({ (*a.borrow()).v } == 14_u32));
    let mut c: S = S { v: 0_u32 };
    c = (*({ a.as_pointer().bind_lvalue().operator_assign_1(1_u32) })
        .as_pointer()
        .upgrade()
        .deref());
    assert!(({ (*a.borrow()).v } == 1_u32));
    assert!((c.v == 1_u32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
