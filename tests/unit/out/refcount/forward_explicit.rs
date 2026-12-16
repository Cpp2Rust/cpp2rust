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
pub const Overload_kIntLvalueOverload: Overload = 3;
pub const Overload_kIntRvalueOverload: Overload = 4;
#[derive(TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Constructors)]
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
pub fn chosen_overload_0(_a0: LvalueRef<Const<Tracked>>) -> Overload {
    let _a0 = _a0.as_pointer();
    return Overload_kLvalueOverload;
}
pub fn chosen_overload_1(_a0: RvalueRef<Tracked>) -> Overload {
    let _a0 = _a0.as_pointer();
    return Overload_kRvalueOverload;
}
pub fn chosen_overload_2(_a0: LvalueRef<Const<i32>>) -> Overload {
    let _a0 = _a0.as_pointer();
    return Overload_kIntLvalueOverload;
}
pub fn chosen_overload_3(_a0: RvalueRef<i32>) -> Overload {
    let _a0 = _a0.as_pointer();
    return Overload_kIntRvalueOverload;
}
pub fn copy_or_move_into_param_4(__return: Ptr<Tracked>, t: ParameterObject<Tracked>) {
    let t = t.as_pointer();
    Tracked::constructor_3(__return.clone(), RvalueRef::bind((t).clone()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Tracked::constructor_1(5));
    assert!(
        ((({ chosen_overload_0(LvalueRef::bind(a.as_pointer(),)) }) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*a.borrow()).v } == 5));
    assert!(
        ((({ chosen_overload_1(RvalueRef::bind(a.as_pointer(),)) }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    assert!(({ (*a.borrow()).v } == 5));
    object!(b, Tracked::constructor_1(6));
    object!(moved, (Tracked), |moved| {
        temporary!(__tmp_0: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0,
                Tracked::constructor_3(__tmp_0.as_pointer(), RvalueRef::bind(b.as_pointer()))
            );
            copy_or_move_into_param_4(moved.clone(), ParameterObject::bind(__tmp_0.as_pointer()))
        })
    });
    assert!(({ (*moved.borrow()).v } == 6));
    assert!(({ (*moved.borrow()).copies } == 0));
    assert!(({ (*moved.borrow()).moves } == 2));
    assert!(({ (*b.borrow()).v } == 0));
    object!(c, Tracked::constructor_1(7));
    object!(copied, (Tracked), |copied| {
        temporary!(__tmp_1: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_1,
                Tracked::constructor_2(__tmp_1.as_pointer(), LvalueRef::bind(c.as_pointer()))
            );
            copy_or_move_into_param_4(copied.clone(), ParameterObject::bind(__tmp_1.as_pointer()))
        })
    });
    assert!(({ (*copied.borrow()).v } == 7));
    assert!(({ (*copied.borrow()).copies } == 1));
    assert!(({ (*copied.borrow()).moves } == 1));
    assert!(({ (*c.borrow()).v } == 7));
    let i: Value<i32> = Rc::new(RefCell::new(8));
    assert!(
        ((({ chosen_overload_2(LvalueRef::bind(i.as_pointer(),)) }) as i32)
            == (Overload_kIntLvalueOverload as i32))
    );
    assert!(
        ((({ chosen_overload_3(RvalueRef::bind(i.as_pointer(),)) }) as i32)
            == (Overload_kIntRvalueOverload as i32))
    );
    assert!(
        ((({ chosen_overload_3(RvalueRef::bind(i.as_pointer(),)) }) as i32)
            == (Overload_kIntRvalueOverload as i32))
    );
    assert!(({ ((*i.borrow()) == 8) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
