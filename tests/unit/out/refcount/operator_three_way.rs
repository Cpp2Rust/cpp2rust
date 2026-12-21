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
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<S>>,
    ) -> libcc2rs::StrongOrdering {
        let this = self.as_pointer();
        let o = o.as_pointer();
        if ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) }) {
            return (*libcc2rs::strong_ordering_less().upgrade().deref());
        }
        if ({ this.with(|__s| __s.v) } > { o.with(|__s| __s.v) }) {
            return (*libcc2rs::strong_ordering_greater().upgrade().deref());
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    assert!(
        (libcc2rs::is_lt(
            ({
                a.as_pointer()
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(b.as_pointer()))
            })
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ({
                b.as_pointer()
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(a.as_pointer()))
            })
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                a.as_pointer()
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(b.as_pointer()))
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ({
                b.as_pointer()
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(a.as_pointer()))
            })
        ))
    );
    assert!(
        (!({
            a.as_pointer()
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(b.as_pointer()))
        }))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    a.as_pointer()
                        .bind_lvalue_const()
                        .operator_cmp(LvalueRef::bind(b.as_pointer()))
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
