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
    pub fn operator_eq(self: LvalueRef<Const<Self>>, mut o: i32) -> bool {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) == o);
    }
    pub fn operator_ne(self: LvalueRef<Const<Self>>, mut o: i32) -> bool {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) != o);
    }
    pub fn operator_lt(self: LvalueRef<Const<Self>>, mut o: i32) -> bool {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) < o);
    }
    pub fn operator_gt(self: LvalueRef<Const<Self>>, mut o: f64) -> bool {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.v) as f64) > o);
    }
    pub fn operator_le(self: LvalueRef<Const<Self>>, mut o: i64) -> bool {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.v) as i64) <= o);
    }
    pub fn operator_ge(self: LvalueRef<Const<Self>>, mut o: Ptr<i8>) -> bool {
        let this = self.as_pointer();
        return ({ this.with(|__s| __s.v) } >= { (((o.read()) as i32) - (('0' as i8) as i32)) });
    }
}
pub fn operator_eq_0(mut a: i32, b: LvalueRef<Const<S>>) -> bool {
    let b = b.as_pointer();
    return ({ a } == { b.with(|__s| __s.v) });
}
pub fn operator_ne_1(mut a: i32, b: LvalueRef<Const<S>>) -> bool {
    let b = b.as_pointer();
    return ({ a } != { b.with(|__s| __s.v) });
}
pub fn operator_lt_2(mut a: i32, b: LvalueRef<Const<S>>) -> bool {
    let b = b.as_pointer();
    return ({ a } < { b.with(|__s| __s.v) });
}
pub fn operator_gt_3(mut a: f64, b: LvalueRef<Const<S>>) -> bool {
    let b = b.as_pointer();
    return ({ a } > { (b.with(|__s| __s.v) as f64) });
}
pub fn operator_le_4(mut a: i64, b: LvalueRef<Const<S>>) -> bool {
    let b = b.as_pointer();
    return ({ a } <= { (b.with(|__s| __s.v) as i64) });
}
pub fn operator_ge_5(mut a: Ptr<i8>, b: LvalueRef<Const<S>>) -> bool {
    let b = b.as_pointer();
    return ({ (((a.read()) as i32) - (('0' as i8) as i32)) } >= { b.with(|__s| __s.v) });
}
pub fn operator_lt_6(a: LvalueRef<S>, mut b: i32) -> bool {
    let a = a.as_pointer();
    return ({ (a.with(|__s| __s.v) + 1) } < { b });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 5 }));
    let cs: Ptr<S> = s.as_pointer();
    assert!(({ (cs).clone().bind_lvalue_const().operator_eq(5,) }));
    assert!(({ (cs).clone().bind_lvalue_const().operator_ne(4,) }));
    assert!(({ (cs).clone().bind_lvalue_const().operator_lt(6,) }));
    assert!(({ (cs).clone().bind_lvalue_const().operator_gt(4.5_f64,) }));
    assert!(({ (cs).clone().bind_lvalue_const().operator_le(5_i64,) }));
    assert!(
        ({
            (cs).clone()
                .bind_lvalue_const()
                .operator_ge(Ptr::<i8>::from_string_literal(b"3"))
        })
    );
    assert!(({ operator_eq_0(5, LvalueRef::bind(s.as_pointer()),) }));
    assert!(({ operator_ne_1(4, LvalueRef::bind(s.as_pointer()),) }));
    assert!(({ operator_lt_2(4, LvalueRef::bind(s.as_pointer()),) }));
    assert!(({ operator_gt_3(5.5_f64, LvalueRef::bind(s.as_pointer()),) }));
    assert!(({ operator_le_4(5_i64, LvalueRef::bind(s.as_pointer()),) }));
    assert!(
        ({
            operator_ge_5(
                Ptr::<i8>::from_string_literal(b"7"),
                LvalueRef::bind(s.as_pointer()),
            )
        })
    );
    assert!(({ operator_lt_6(LvalueRef::bind(s.as_pointer()), 7,) }));
    assert!((!({ operator_lt_6(LvalueRef::bind(s.as_pointer()), 6,) })));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
