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
    pub fn operator_bitnot(self: LvalueRef<Const<Self>>) -> S {
        let this = self.as_pointer();
        return S {
            v: !this.with(|__s| __s.v),
        };
    }
    pub fn operator_bitand(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } & { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_bitor(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } | { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_bitxor(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } ^ { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_shl(self: LvalueRef<Const<Self>>, mut n: i32) -> S {
        let this = self.as_pointer();
        return S {
            v: (this.with(|__s| __s.v) << n),
        };
    }
    pub fn operator_shr(self: LvalueRef<Const<Self>>, mut n: i32) -> S {
        let this = self.as_pointer();
        return S {
            v: (this.with(|__s| __s.v) >> n),
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 12_u32 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 10_u32 }));
    assert!(({ ({ a.as_pointer().bind_lvalue_const().operator_bitnot() }).v } == !12_u32));
    assert!(
        ({
            ({
                a.as_pointer()
                    .bind_lvalue_const()
                    .operator_bitand(LvalueRef::bind(b.as_pointer()))
            })
            .v
        } == 8_u32)
    );
    assert!(
        ({
            ({
                a.as_pointer()
                    .bind_lvalue_const()
                    .operator_bitor(LvalueRef::bind(b.as_pointer()))
            })
            .v
        } == 14_u32)
    );
    assert!(
        ({
            ({
                a.as_pointer()
                    .bind_lvalue_const()
                    .operator_bitxor(LvalueRef::bind(b.as_pointer()))
            })
            .v
        } == 6_u32)
    );
    assert!(({ ({ a.as_pointer().bind_lvalue_const().operator_shl(2,) }).v } == 48_u32));
    assert!(({ ({ a.as_pointer().bind_lvalue_const().operator_shr(2,) }).v } == 3_u32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
