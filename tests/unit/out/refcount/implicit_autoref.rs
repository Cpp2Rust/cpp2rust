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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, v)));
    }
}
pub fn write_through_0(mut p: Ptr<i32>) {
    p.write(42);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(10))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(20))).as_pointer()).bind_rvalue(),
    );
    let mut p: Ptr<CxxVector<i32>> = (v.as_pointer());
    let mut a: i32 = ((CxxVector::element(((p).clone()).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_pointer()
        .read());
    (CxxVector::element(((p).clone()).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_pointer()
        .write(30);
    object!(h, Holder::constructor_1());
    CxxVector::push_back_rvalue(
        (field_ptr!(h.as_pointer(), v)).bind_lvalue(),
        ((Rc::new(RefCell::new(40))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (field_ptr!(h.as_pointer(), v)).bind_lvalue(),
        ((Rc::new(RefCell::new(50))).as_pointer()).bind_rvalue(),
    );
    let mut hp: Ptr<Holder> = (h.as_pointer());
    let mut b: i32 = ((CxxVector::element((field_ptr!((hp), v)).bind_lvalue(), (0_usize))
        .bind_lvalue())
    .as_pointer()
    .read());
    (CxxVector::element((field_ptr!((hp), v)).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_pointer()
        .write(60);
    assert!((a == 10));
    assert!(
        (((CxxVector::element(((p).clone()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 30)
    );
    assert!((b == 40));
    assert!(
        (((CxxVector::element((field_ptr!((hp), v)).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 60)
    );
    ({
        write_through_0(
            ((CxxVector::at(((p).clone()).bind_lvalue(), (0_usize)).bind_lvalue()).as_pointer()),
        )
    });
    assert!(
        (((CxxVector::element(((p).clone()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 42)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
