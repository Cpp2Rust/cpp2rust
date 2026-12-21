extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type Overload = u32;
pub const Overload_kMutableOverload: Overload = 1;
pub const Overload_kConstOverload: Overload = 2;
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
    pub fn f_1(this: LvalueRef<Self>) -> Overload {
        let this = this.as_pointer();
        return Overload_kMutableOverload;
    }
    pub fn f_2(this: LvalueRef<Const<Self>>) -> Overload {
        let this = this.as_pointer();
        return Overload_kConstOverload;
    }
    pub fn value_ref_3(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, v));
    }
    pub fn value_ref_4(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, v));
    }
}
pub fn g_0(_a0: LvalueRef<S>) -> Overload {
    let _a0 = _a0.as_pointer();
    return Overload_kMutableOverload;
}
pub fn g_1(_a0: LvalueRef<Const<S>>) -> Overload {
    let _a0 = _a0.as_pointer();
    return Overload_kConstOverload;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 7 }));
    assert!(
        ((({ S::f_1(LvalueRef::bind(s.as_pointer()),) }) as i32)
            == (Overload_kMutableOverload as i32))
    );
    assert!(
        ((({ S::f_2(LvalueRef::bind(s.as_pointer()),) }) as i32)
            == (Overload_kConstOverload as i32))
    );
    assert!(
        ((({ g_0(LvalueRef::bind(s.as_pointer()),) }) as i32)
            == (Overload_kMutableOverload as i32))
    );
    assert!(
        ((({ g_1(LvalueRef::bind(s.as_pointer()),) }) as i32) == (Overload_kConstOverload as i32))
    );
    ({ S::value_ref_3(LvalueRef::bind(s.as_pointer())) })
        .as_pointer()
        .write(9);
    assert!(({ (*s.borrow()).v } == 9));
    assert!(
        ((({ S::value_ref_4(LvalueRef::bind(s.as_pointer()),) })
            .as_pointer()
            .read())
            == 9)
    );
    let cs: Ptr<S> = s.as_pointer();
    assert!(
        ((({ S::f_2(LvalueRef::bind((cs).clone()),) }) as i32) == (Overload_kConstOverload as i32))
    );
    assert!((cs.with(|__s| __s.v) == 9));
    let mut p: Ptr<S> = (s.as_pointer());
    field!(p, v).write(11);
    assert!(({ (*s.borrow()).v } == 11));
    assert!(
        ((({ S::f_1(LvalueRef::bind((p).clone()),) }) as i32)
            == (Overload_kMutableOverload as i32))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
