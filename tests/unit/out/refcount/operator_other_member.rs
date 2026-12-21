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
#[byte_size(1)]
pub struct Static {}
impl Static {
    pub fn operator_call(mut a: i32, mut b: i32) -> i32 {
        return (a * b);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn operator_call_1(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return this.with(|__s| __s.v);
    }
    pub fn operator_call_2(self: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) + a);
    }
    pub fn operator_call_3(self: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> i32 {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.v) + a) + b);
    }
    pub fn operator_comma(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ (this.with(|__s| __s.v) * 10) } + { o.with(|__s| __s.v) }),
        };
    }
    pub fn to_i32(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return this.with(|__s| __s.v);
    }
    pub fn to_bool(self: LvalueRef<Const<Self>>) -> bool {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) != 0);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 3 }));
    let t: Value<S> = Rc::new(RefCell::new(S { v: 4 }));
    assert!((({ s.as_pointer().bind_lvalue_const().operator_call_1() }) == 3));
    assert!((({ s.as_pointer().bind_lvalue_const().operator_call_2(1,) }) == 4));
    assert!((({ s.as_pointer().bind_lvalue_const().operator_call_3(1, 2,) }) == 6));
    assert!(
        ({
            ({
                s.as_pointer()
                    .bind_lvalue_const()
                    .operator_comma(LvalueRef::bind(t.as_pointer()))
            })
            .v
        } == 34)
    );
    let mut i: i32 = ({ s.as_pointer().bind_lvalue_const().to_i32() });
    assert!((i == 3));
    assert!(((({ s.as_pointer().bind_lvalue_const().to_i32() }) + 1) == 4));
    if ({ s.as_pointer().bind_lvalue_const().to_bool() }) {
        assert!(({ s.as_pointer().bind_lvalue_const().to_bool() }));
    } else {
        assert!((false));
    }
    let z: Value<S> = Rc::new(RefCell::new(S { v: 0 }));
    assert!(({ s.as_pointer().bind_lvalue_const().to_bool() }));
    assert!((!({ z.as_pointer().bind_lvalue_const().to_bool() })));
    assert!(
        (({ s.as_pointer().bind_lvalue_const().to_bool() })
            && (!({ z.as_pointer().bind_lvalue_const().to_bool() })))
    );
    let st: Value<Static> = Rc::new(RefCell::new(<Static>::default()));
    assert!((({ Static::operator_call(6, 7,) }) == 42));
    {
        temporary!(__tmp_0: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                (temporary!(__tmp_0 = Rc::new(RefCell::new(S { v: 5 }))))
                    .bind_lvalue_const()
                    .operator_call_1()
            }) == 5)
        )
    };
    {
        temporary!(__tmp_1: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                (temporary!(__tmp_1 = Rc::new(RefCell::new(S { v: 5 }))))
                    .bind_lvalue_const()
                    .operator_call_3(1, 1)
            }) == 7)
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
