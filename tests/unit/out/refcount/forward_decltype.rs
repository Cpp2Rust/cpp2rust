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
pub fn forward_by_decltype_2(x: LvalueRef<Tracked>) -> Overload {
    let x = x.as_pointer();
    return ({ chosen_overload_0(LvalueRef::bind((x).clone())) });
}
pub fn forward_by_decltype_3(x: RvalueRef<Tracked>) -> Overload {
    let x = x.as_pointer();
    return ({ chosen_overload_1(RvalueRef::bind((x).clone())) });
}
pub fn forward_abbreviated_4(x: LvalueRef<Tracked>) -> Overload {
    let x = x.as_pointer();
    return ({ chosen_overload_0(LvalueRef::bind((x).clone())) });
}
pub fn forward_abbreviated_5(x: RvalueRef<Tracked>) -> Overload {
    let x = x.as_pointer();
    return ({ chosen_overload_1(RvalueRef::bind((x).clone())) });
}
pub fn forward_abbreviated_pack_6(args_0: LvalueRef<Tracked>, args_1: RvalueRef<Tracked>) -> i32 {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    return ({ (({ chosen_overload_0(LvalueRef::bind((args_0).clone())) }) as i32) } + {
        (({ chosen_overload_1(RvalueRef::bind((args_1).clone())) }) as i32)
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Tracked::constructor_1(3));
    assert!(
        ((({ forward_by_decltype_2(LvalueRef::bind(a.as_pointer()),) }) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*a.borrow()).v } == 3));
    {
        temporary!(__tmp_0: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(__tmp_0, Tracked::constructor_1(__tmp_0.as_pointer(), 4));
                forward_by_decltype_3(RvalueRef::bind(__tmp_0.as_pointer()))
            }) as i32)
                == (Overload_kRvalueOverload as i32))
        )
    };
    object!(b, Tracked::constructor_1(5));
    assert!(
        ((({ forward_abbreviated_4(LvalueRef::bind(b.as_pointer()),) }) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*b.borrow()).v } == 5));
    {
        temporary!(__tmp_1: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(__tmp_1, Tracked::constructor_1(__tmp_1.as_pointer(), 6));
                forward_abbreviated_5(RvalueRef::bind(__tmp_1.as_pointer()))
            }) as i32)
                == (Overload_kRvalueOverload as i32))
        )
    };
    object!(c, Tracked::constructor_1(7));
    {
        temporary!(__tmp_2: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_2, Tracked::constructor_1(__tmp_2.as_pointer(), 8));
                forward_abbreviated_pack_6(
                    LvalueRef::bind(c.as_pointer()),
                    RvalueRef::bind(__tmp_2.as_pointer()),
                )
            }) == ((Overload_kLvalueOverload as i32) + (Overload_kRvalueOverload as i32)))
        )
    };
    assert!(({ (*c.borrow()).v } == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
