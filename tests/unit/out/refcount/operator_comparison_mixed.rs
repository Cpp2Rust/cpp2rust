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
    pub fn operator_eq(this: LvalueRef<Const<Self>>, mut o: i32) -> bool {
        let this = this.as_pointer();
        return (this.with(|__s| __s.v) == o);
    }
    pub fn operator_ne(this: LvalueRef<Const<Self>>, mut o: i32) -> bool {
        let this = this.as_pointer();
        return (this.with(|__s| __s.v) != o);
    }
    pub fn operator_lt(this: LvalueRef<Const<Self>>, mut o: i32) -> bool {
        let this = this.as_pointer();
        return (this.with(|__s| __s.v) < o);
    }
    pub fn operator_gt(this: LvalueRef<Const<Self>>, mut o: f64) -> bool {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.v) as f64) > o);
    }
    pub fn operator_le(this: LvalueRef<Const<Self>>, mut o: i64) -> bool {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.v) as i64) <= o);
    }
    pub fn operator_ge(this: LvalueRef<Const<Self>>, mut o: Ptr<i8>) -> bool {
        let this = this.as_pointer();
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
    assert!(({ S::operator_eq(LvalueRef::bind((cs).clone()), 5,) }));
    assert!(({ S::operator_ne(LvalueRef::bind((cs).clone()), 4,) }));
    assert!(({ S::operator_lt(LvalueRef::bind((cs).clone()), 6,) }));
    assert!(({ S::operator_gt(LvalueRef::bind((cs).clone()), 4.5_f64,) }));
    assert!(({ S::operator_le(LvalueRef::bind((cs).clone()), 5_i64,) }));
    assert!(
        ({
            S::operator_ge(
                LvalueRef::bind((cs).clone()),
                Ptr::<i8>::from_string_literal(b"3"),
            )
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
