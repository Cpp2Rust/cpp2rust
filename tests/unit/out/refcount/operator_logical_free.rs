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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
operators!(
    S,
    logical_not = |__lhs| -> bool { ({ operator_not_0(LvalueRef::bind((__lhs).clone()),) }) },
    logical_and = |__lhs, __rhs| -> bool {
        ({
            operator_and_1(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    logical_or = |__lhs, __rhs| -> bool {
        ({
            operator_or_2(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn operator_not_0(a: LvalueRef<Const<S>>) -> bool {
    let a = a.as_pointer();
    return (a.with(|__s| __s.v) == 0);
}
pub fn operator_and_1(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return (a.with(|__s| __s.v) != 0) && (b.with(|__s| __s.v) != 0);
}
pub fn operator_or_2(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return (a.with(|__s| __s.v) != 0) || (b.with(|__s| __s.v) != 0);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let f: Value<S> = Rc::new(RefCell::new(S { v: 0 }));
    assert!(({ operator_not_0(LvalueRef::bind(f.as_pointer()),) }));
    assert!((!({ operator_not_0(LvalueRef::bind(t.as_pointer()),) })));
    assert!(
        ({
            operator_and_1(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind(t.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_and_1(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind(f.as_pointer()),
            )
        }))
    );
    assert!(
        ({
            operator_or_2(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind(f.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_or_2(
                LvalueRef::bind(f.as_pointer()),
                LvalueRef::bind(f.as_pointer()),
            )
        }))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
