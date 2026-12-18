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
impl S {
    pub fn operator_not(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_pointer();
        return (this.with(|__s| __s.v) == 0);
    }
    pub fn operator_and(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return (this.with(|__s| __s.v) != 0) && (o.with(|__s| __s.v) != 0);
    }
    pub fn operator_or(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return (this.with(|__s| __s.v) != 0) || (o.with(|__s| __s.v) != 0);
    }
}
operators!(
    S,
    logical_not = |__lhs| -> bool { ({ S::operator_not(LvalueRef::bind((__lhs).clone()),) }) },
    logical_and = |__lhs, __rhs| -> bool {
        ({
            S::operator_and(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    logical_or = |__lhs, __rhs| -> bool {
        ({
            S::operator_or(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let f: Value<S> = Rc::new(RefCell::new(S { v: 0 }));
    assert!(({ S::operator_not(LvalueRef::bind(f.as_pointer()),) }));
    assert!((!({ S::operator_not(LvalueRef::bind(t.as_pointer()),) })));
    assert!(
        ({
            S::operator_and(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind(t.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            S::operator_and(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind(f.as_pointer()),
            )
        }))
    );
    assert!(
        ({
            S::operator_or(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind(f.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            S::operator_or(
                LvalueRef::bind(f.as_pointer()),
                LvalueRef::bind(f.as_pointer()),
            )
        }))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
