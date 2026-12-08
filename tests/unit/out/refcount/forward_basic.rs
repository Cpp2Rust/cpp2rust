extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type Overload = u32;
pub const Overload_kLvalueOverload: Overload = 1;
pub const Overload_kRvalueOverload: Overload = 2;
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Tracked >>)]
#[constructor(constructor_3, RvalueRef<Tracked >)]
#[byte_size(12)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl Tracked {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write((o.with(|__s| __s.copies) + 1));
        field!(this, moves).write(o.with(|__s| __s.moves));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Tracked>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write(o.with(|__s| __s.copies));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
impl IsNothrowMoveConstructible for Tracked {
    type Type = FalseType;
}
impl IsCopyConstructible for Tracked {
    type Type = TrueType;
}
pub fn chosen_overload_0(_a0: Ptr<Tracked>) -> Overload {
    return Overload_kLvalueOverload;
}
pub fn chosen_overload_1(_a0: Ptr<Tracked>) -> Overload {
    return Overload_kRvalueOverload;
}
impl Holder {
    pub fn constructor_1_1(this: Ptr<Self>, x: LvalueRef<Tracked>) {
        let x = x.as_pointer();
        Tracked::constructor_2(field_ptr!(this, t), LvalueRef::bind((x).clone()));
    }
}
impl Holder {
    pub fn constructor_1_2(this: Ptr<Self>, x: RvalueRef<Tracked>) {
        let x = x.as_pointer();
        Tracked::constructor_3(field_ptr!(this, t), RvalueRef::bind((x).clone()));
    }
}
#[derive(CppRecord, DefaultInitializable, Memberwise)]
#[memberwise(copy_constructor, move_constructor)]
#[derive(Constructors)]
#[constructor(constructor_1_1, LvalueRef<Tracked >)]
#[constructor(constructor_1_2, RvalueRef<Tracked >)]
#[byte_size(12)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(12)]
    pub t: Tracked,
}
impl Holder {}
impl IsNothrowMoveConstructible for Holder {
    type Type = FalseType;
}
impl IsCopyConstructible for Holder {
    type Type = TrueType;
}
pub fn forward_once_2(x: Ptr<Tracked>) -> Overload {
    return ({ chosen_overload_0((x).clone()) });
}
pub fn forward_once_3(x: Ptr<Tracked>) -> Overload {
    return ({ chosen_overload_1((x).clone()) });
}
pub fn forward_twice_4(x: Ptr<Tracked>) -> Overload {
    return ({ forward_once_2((x).clone()) });
}
pub fn forward_twice_5(x: Ptr<Tracked>) -> Overload {
    return ({ forward_once_3((x).clone()) });
}
pub fn forward_into_ctor_6(__return: Ptr<Holder>, x: Ptr<Tracked>) {
    Holder::constructor_1_1(__return.clone(), LvalueRef::bind((x).clone()));
    return;
}
pub fn forward_into_ctor_7(__return: Ptr<Holder>, x: Ptr<Tracked>) {
    Holder::constructor_1_2(__return.clone(), RvalueRef::bind((x).clone()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(lvalue, Tracked::constructor_1(7));
    assert!(
        ((({ forward_once_2(lvalue.as_pointer(),) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*lvalue.borrow()).v } == 7));
    assert!(
        ((({
            let _x: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_1(_x.as_pointer(), 8);
            forward_once_3(_x.as_pointer())
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    object!(relayed, Tracked::constructor_1(9));
    assert!(
        ((({ forward_twice_4(relayed.as_pointer(),) }) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*relayed.borrow()).v } == 9));
    assert!(
        ((({
            let _x: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_1(_x.as_pointer(), 10);
            forward_twice_5(_x.as_pointer())
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    object!(kept, Tracked::constructor_1(11));
    object!(from_lvalue, Holder, |from_lvalue| ({
        forward_into_ctor_6(from_lvalue.clone(), kept.as_pointer())
    }));
    assert!(({ (*from_lvalue.borrow()).t.v } == 11));
    assert!(({ (*from_lvalue.borrow()).t.copies } == 1));
    assert!(({ (*from_lvalue.borrow()).t.moves } == 0));
    assert!(({ (*kept.borrow()).v } == 11));
    object!(from_rvalue, Holder, |from_rvalue| ({
        let _x: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Tracked::constructor_1(_x.as_pointer(), 12);
        forward_into_ctor_7(from_rvalue.clone(), _x.as_pointer())
    }));
    assert!(({ (*from_rvalue.borrow()).t.v } == 12));
    assert!(({ (*from_rvalue.borrow()).t.copies } == 0));
    assert!(({ (*from_rvalue.borrow()).t.moves } == 1));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
