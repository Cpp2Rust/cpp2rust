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
    pub fn operator_not(self: LvalueRef<Const<Self>>) -> bool {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) == 0);
    }
    pub fn operator_and(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return (this.with(|__s| __s.v) != 0) && (o.with(|__s| __s.v) != 0);
    }
    pub fn operator_or(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return (this.with(|__s| __s.v) != 0) || (o.with(|__s| __s.v) != 0);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let f: Value<S> = Rc::new(RefCell::new(S { v: 0 }));
    assert!(({ f.as_pointer().bind_lvalue_const().operator_not() }));
    assert!((!({ t.as_pointer().bind_lvalue_const().operator_not() })));
    assert!(
        ({
            t.as_pointer()
                .bind_lvalue_const()
                .operator_and(LvalueRef::bind(t.as_pointer()))
        })
    );
    assert!(
        (!({
            t.as_pointer()
                .bind_lvalue_const()
                .operator_and(LvalueRef::bind(f.as_pointer()))
        }))
    );
    assert!(
        ({
            t.as_pointer()
                .bind_lvalue_const()
                .operator_or(LvalueRef::bind(f.as_pointer()))
        })
    );
    assert!(
        (!({
            f.as_pointer()
                .bind_lvalue_const()
                .operator_or(LvalueRef::bind(f.as_pointer()))
        }))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
