#![feature(arbitrary_self_types)]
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
    pub fn constructor_1(self: Ptr<Self>, mut v: i32) {
        field!(self, v).write(v);
        field!(self, copies).write(0);
        field!(self, moves).write(0);
    }
    pub fn constructor_2(self: Ptr<Self>, o: LvalueRef<Const<Tracked>>) {
        let o = o.as_pointer();
        field!(self, v).write(o.with(|__s| __s.v));
        field!(self, copies).write((o.with(|__s| __s.copies) + 1));
        field!(self, moves).write(o.with(|__s| __s.moves));
    }
    pub fn constructor_3(self: Ptr<Self>, o: RvalueRef<Tracked>) {
        let o = o.as_pointer();
        field!(self, v).write(o.with(|__s| __s.v));
        field!(self, copies).write(o.with(|__s| __s.copies));
        field!(self, moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
pub fn chosen_overload_0(_a0: LvalueRef<Const<Tracked>>) -> Overload {
    let _a0 = _a0.as_pointer();
    return Overload_kLvalueOverload;
}
pub fn chosen_overload_1(_a0: RvalueRef<Tracked>) -> Overload {
    let _a0 = _a0.as_pointer();
    return Overload_kRvalueOverload;
}
impl Holder {
    pub fn constructor_1_1(self: Ptr<Self>, x: LvalueRef<Tracked>) {
        let x = x.as_pointer();
        Tracked::constructor_2(field_ptr!(self, t), LvalueRef::bind((x).clone()));
    }
}
impl Holder {
    pub fn constructor_1_2(self: Ptr<Self>, x: RvalueRef<Tracked>) {
        let x = x.as_pointer();
        Tracked::constructor_3(field_ptr!(self, t), RvalueRef::bind((x).clone()));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(12)]
    pub t: Tracked,
}
impl Holder {
    pub fn constructor_3(self: Ptr<Self>, _a0: LvalueRef<Const<Holder>>) {
        let _a0 = _a0.as_pointer();
        Tracked::constructor_2(field_ptr!(self, t), LvalueRef::bind(field_ptr!(_a0, t)));
    }
    pub fn constructor_4(self: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        Tracked::constructor_3(field_ptr!(self, t), RvalueRef::bind(field_ptr!(_a0, t)));
    }
}
pub fn forward_once_2(x: LvalueRef<Tracked>) -> Overload {
    let x = x.as_pointer();
    return ({ chosen_overload_0(LvalueRef::bind((x).clone())) });
}
pub fn forward_once_3(x: RvalueRef<Tracked>) -> Overload {
    let x = x.as_pointer();
    return ({ chosen_overload_1(RvalueRef::bind((x).clone())) });
}
pub fn forward_twice_4(x: LvalueRef<Tracked>) -> Overload {
    let x = x.as_pointer();
    return ({ forward_once_2(LvalueRef::bind((x).clone())) });
}
pub fn forward_twice_5(x: RvalueRef<Tracked>) -> Overload {
    let x = x.as_pointer();
    return ({ forward_once_3(RvalueRef::bind((x).clone())) });
}
pub fn forward_into_ctor_6(__return: Ptr<Holder>, x: LvalueRef<Tracked>) {
    let x = x.as_pointer();
    Holder::constructor_1_1(__return.clone(), LvalueRef::bind((x).clone()));
    return;
}
pub fn forward_into_ctor_7(__return: Ptr<Holder>, x: RvalueRef<Tracked>) {
    let x = x.as_pointer();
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
        ((({ forward_once_2(LvalueRef::bind(lvalue.as_pointer()),) }) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*lvalue.borrow()).v } == 7));
    {
        temporary!(__tmp_0: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(__tmp_0, Tracked::constructor_1(__tmp_0.as_pointer(), 8));
                forward_once_3(RvalueRef::bind(__tmp_0.as_pointer()))
            }) as i32)
                == (Overload_kRvalueOverload as i32))
        )
    };
    object!(relayed, Tracked::constructor_1(9));
    assert!(
        ((({ forward_twice_4(LvalueRef::bind(relayed.as_pointer()),) }) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*relayed.borrow()).v } == 9));
    {
        temporary!(__tmp_1: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(__tmp_1, Tracked::constructor_1(__tmp_1.as_pointer(), 10));
                forward_twice_5(RvalueRef::bind(__tmp_1.as_pointer()))
            }) as i32)
                == (Overload_kRvalueOverload as i32))
        )
    };
    object!(kept, Tracked::constructor_1(11));
    object!(from_lvalue, (Holder), |from_lvalue| ({
        forward_into_ctor_6(from_lvalue.clone(), LvalueRef::bind(kept.as_pointer()))
    }));
    assert!(({ (*from_lvalue.borrow()).t.v } == 11));
    assert!(({ (*from_lvalue.borrow()).t.copies } == 1));
    assert!(({ (*from_lvalue.borrow()).t.moves } == 0));
    assert!(({ (*kept.borrow()).v } == 11));
    object!(from_rvalue, (Holder), |from_rvalue| {
        temporary!(__tmp_2: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_2, Tracked::constructor_1(__tmp_2.as_pointer(), 12));
            forward_into_ctor_7(from_rvalue.clone(), RvalueRef::bind(__tmp_2.as_pointer()))
        })
    });
    assert!(({ (*from_rvalue.borrow()).t.v } == 12));
    assert!(({ (*from_rvalue.borrow()).t.copies } == 0));
    assert!(({ (*from_rvalue.borrow()).t.moves } == 1));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
