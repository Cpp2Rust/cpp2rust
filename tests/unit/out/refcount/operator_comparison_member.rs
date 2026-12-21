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
    pub fn operator_eq(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
    pub fn operator_ne(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } != { o.with(|__s| __s.v) });
    }
    pub fn operator_lt_3(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
    pub fn operator_gt(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } > { o.with(|__s| __s.v) });
    }
    pub fn operator_le(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } <= { o.with(|__s| __s.v) });
    }
    pub fn operator_ge(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } >= { o.with(|__s| __s.v) });
    }
    pub fn operator_lt_7(self: LvalueRef<Const<Self>>, mut o: i32) -> bool {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) < o);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    let c: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    assert!(
        ({
            a.as_pointer()
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(c.as_pointer()))
        })
    );
    assert!(
        ({
            a.as_pointer()
                .bind_lvalue_const()
                .operator_ne(LvalueRef::bind(b.as_pointer()))
        })
    );
    assert!(
        ({
            a.as_pointer()
                .bind_lvalue_const()
                .operator_lt_3(LvalueRef::bind(b.as_pointer()))
        })
    );
    assert!(
        ({
            b.as_pointer()
                .bind_lvalue_const()
                .operator_gt(LvalueRef::bind(a.as_pointer()))
        })
    );
    assert!(
        ({
            a.as_pointer()
                .bind_lvalue_const()
                .operator_le(LvalueRef::bind(c.as_pointer()))
        })
    );
    assert!(
        ({
            a.as_pointer()
                .bind_lvalue_const()
                .operator_ge(LvalueRef::bind(c.as_pointer()))
        })
    );
    assert!(
        (!({
            b.as_pointer()
                .bind_lvalue_const()
                .operator_lt_3(LvalueRef::bind(a.as_pointer()))
        }))
    );
    assert!(({ a.as_pointer().bind_lvalue_const().operator_lt_7(5,) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
