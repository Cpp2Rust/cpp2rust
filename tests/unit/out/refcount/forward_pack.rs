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
pub const Overload_kIntLvalueOverload: Overload = 3;
pub const Overload_kIntRvalueOverload: Overload = 4;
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
pub fn chosen_overload_2(_a0: LvalueRef<Const<i32>>) -> Overload {
    let _a0 = _a0.as_pointer();
    return Overload_kIntLvalueOverload;
}
pub fn chosen_overload_3(_a0: RvalueRef<i32>) -> Overload {
    let _a0 = _a0.as_pointer();
    return Overload_kIntRvalueOverload;
}
pub fn forward_pack_4() -> i32 {
    let mut digits: i32 = 0;
    ();
    return digits;
}
pub fn forward_pack_5(args: LvalueRef<Tracked>) -> i32 {
    let args = args.as_pointer();
    let mut digits: i32 = 0;
    digits =
        ({ (digits * 10) } + { (({ chosen_overload_0(LvalueRef::bind((args).clone())) }) as i32) });
    return digits;
}
pub fn forward_pack_6(args: RvalueRef<Tracked>) -> i32 {
    let args = args.as_pointer();
    let mut digits: i32 = 0;
    digits =
        ({ (digits * 10) } + { (({ chosen_overload_1(RvalueRef::bind((args).clone())) }) as i32) });
    return digits;
}
pub fn forward_pack_7(
    args_0: LvalueRef<Tracked>,
    args_1: RvalueRef<Tracked>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let mut digits: i32 = 0;
    {
        digits = ({ (digits * 10) } + {
            (({ chosen_overload_0(LvalueRef::bind((args_0).clone())) }) as i32)
        });
        {
            digits = ({ (digits * 10) } + {
                (({ chosen_overload_1(RvalueRef::bind((args_1).clone())) }) as i32)
            });
            {
                digits = ({ (digits * 10) } + {
                    (({ chosen_overload_2(LvalueRef::bind((args_2).clone())) }) as i32)
                });
                digits = ({ (digits * 10) } + {
                    (({ chosen_overload_3(RvalueRef::bind((args_3).clone())) }) as i32)
                })
            }
        }
    };
    return digits;
}
impl Pair {
    pub fn constructor_1_1(self: Ptr<Self>, x: LvalueRef<Tracked>, y: RvalueRef<Tracked>) {
        let x = x.as_pointer();
        let y = y.as_pointer();
        Tracked::constructor_2(field_ptr!(self, a), LvalueRef::bind((x).clone()));
        Tracked::constructor_3(field_ptr!(self, b), RvalueRef::bind((y).clone()));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct Pair {
    #[offset(0)]
    #[byte_size(12)]
    pub a: Tracked,
    #[offset(12)]
    #[byte_size(12)]
    pub b: Tracked,
}
impl Pair {
    pub fn constructor_3(self: Ptr<Self>, _a0: LvalueRef<Const<Pair>>) {
        let _a0 = _a0.as_pointer();
        Tracked::constructor_2(field_ptr!(self, a), LvalueRef::bind(field_ptr!(_a0, a)));
        Tracked::constructor_2(field_ptr!(self, b), LvalueRef::bind(field_ptr!(_a0, b)));
    }
    pub fn constructor_4(self: Ptr<Self>, _a0: RvalueRef<Pair>) {
        let _a0 = _a0.as_pointer();
        Tracked::constructor_3(field_ptr!(self, a), RvalueRef::bind(field_ptr!(_a0, a)));
        Tracked::constructor_3(field_ptr!(self, b), RvalueRef::bind(field_ptr!(_a0, b)));
    }
}
pub fn forward_pack_into_ctor_8(
    __return: Ptr<Pair>,
    args_0: LvalueRef<Tracked>,
    args_1: RvalueRef<Tracked>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    Pair::constructor_1_1(
        __return.clone(),
        LvalueRef::bind((args_0).clone()),
        RvalueRef::bind((args_1).clone()),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ forward_pack_4() }) == 0));
    object!(a, Tracked::constructor_1(1));
    assert!(
        (({ forward_pack_5(LvalueRef::bind(a.as_pointer()),) })
            == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*a.borrow()).v } == 1));
    {
        temporary!(__tmp_0: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_0, Tracked::constructor_1(__tmp_0.as_pointer(), 2));
                forward_pack_6(RvalueRef::bind(__tmp_0.as_pointer()))
            }) == (Overload_kRvalueOverload as i32))
        )
    };
    let i: Value<i32> = Rc::new(RefCell::new(3));
    {
        temporary!(__tmp_1: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_1, Tracked::constructor_1(__tmp_1.as_pointer(), 4));
                temporary!(__tmp_2 = Rc::new(RefCell::new(5)));
                forward_pack_7(
                    LvalueRef::bind(a.as_pointer()),
                    RvalueRef::bind(__tmp_1.as_pointer()),
                    LvalueRef::bind(i.as_pointer()),
                    RvalueRef::bind(__tmp_2.as_pointer()),
                )
            }) == 1234)
        )
    };
    assert!(({ (*a.borrow()).v } == 1));
    assert!(({ ((*i.borrow()) == 3) }));
    object!(lhs, Tracked::constructor_1(6));
    object!(p, (Pair), |p| {
        temporary!(__tmp_3: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_3, Tracked::constructor_1(__tmp_3.as_pointer(), 7));
            forward_pack_into_ctor_8(
                p.clone(),
                LvalueRef::bind(lhs.as_pointer()),
                RvalueRef::bind(__tmp_3.as_pointer()),
            )
        })
    });
    assert!(({ (*p.borrow()).a.v } == 6));
    assert!(({ (*p.borrow()).a.copies } == 1));
    assert!(({ (*p.borrow()).b.v } == 7));
    assert!(({ (*p.borrow()).b.copies } == 0));
    assert!(({ (*p.borrow()).b.moves } == 1));
    assert!(({ (*lhs.borrow()).v } == 6));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
