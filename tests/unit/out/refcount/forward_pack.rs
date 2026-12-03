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
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(12)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl ConstructibleFrom<(i32,)> for Tracked {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
}
impl ConvertibleTo<Tracked> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Tracked {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Tracked as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Tracked> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Tracked {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Tracked as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Tracked> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Tracked {
    fn constructor(this: Ptr<Self>, (o,): (LvalueRef<Const<Tracked>>,)) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write((o.with(|__s| __s.copies) + 1));
        field!(this, moves).write(o.with(|__s| __s.moves));
    }
}
impl CopyConstructible for Tracked {}
impl ConvertibleTo<Tracked> for LvalueRef<Const<Tracked>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Tracked {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<Tracked>,)) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write(o.with(|__s| __s.copies));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
impl MoveConstructible for Tracked {}
impl ConvertibleTo<Tracked> for RvalueRef<Tracked> {}
pub fn chosen_overload_0(_a0: Ptr<Tracked>) -> Overload {
    return Overload_kLvalueOverload;
}
pub fn chosen_overload_1(_a0: Ptr<Tracked>) -> Overload {
    return Overload_kRvalueOverload;
}
pub fn chosen_overload_2(_a0: Ptr<i32>) -> Overload {
    return Overload_kIntLvalueOverload;
}
pub fn chosen_overload_3(_a0: Ptr<i32>) -> Overload {
    return Overload_kIntRvalueOverload;
}
pub fn forward_pack_4() -> i32 {
    let mut digits: i32 = 0;
    ();
    return digits;
}
pub fn forward_pack_5(args: Ptr<Tracked>) -> i32 {
    let mut digits: i32 = 0;
    digits = ({ (digits * 10) } + { (({ chosen_overload_0((args).clone()) }) as i32) });
    return digits;
}
pub fn forward_pack_6(args: Ptr<Tracked>) -> i32 {
    let mut digits: i32 = 0;
    digits = ({ (digits * 10) } + { (({ chosen_overload_1((args).clone()) }) as i32) });
    return digits;
}
pub fn forward_pack_7(
    args_0: Ptr<Tracked>,
    args_1: Ptr<Tracked>,
    args_2: Ptr<i32>,
    args_3: Ptr<i32>,
) -> i32 {
    let mut digits: i32 = 0;
    {
        digits = ({ (digits * 10) } + { (({ chosen_overload_0((args_0).clone()) }) as i32) });
        {
            digits = ({ (digits * 10) } + { (({ chosen_overload_1((args_1).clone()) }) as i32) });
            {
                digits =
                    ({ (digits * 10) } + { (({ chosen_overload_2((args_2).clone()) }) as i32) });
                digits =
                    ({ (digits * 10) } + { (({ chosen_overload_3((args_3).clone()) }) as i32) })
            }
        }
    };
    return digits;
}
impl ConstructibleFrom<(LvalueRef<Tracked>, RvalueRef<Tracked>)> for Pair {
    fn constructor(this: Ptr<Self>, (x, y): (LvalueRef<Tracked>, RvalueRef<Tracked>)) {
        let x = x.as_pointer();
        let y = y.as_pointer();
        <Tracked as ConstructibleFrom<(LvalueRef<Const<Tracked>>,)>>::constructor(
            field_ptr!(this, a),
            (LvalueRef::bind((x).clone()),),
        );
        <Tracked as ConstructibleFrom<(RvalueRef<Tracked>,)>>::constructor(
            field_ptr!(this, b),
            (RvalueRef::bind((y).clone()),),
        );
    }
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Memberwise, Default,
)]
#[memberwise(copy_constructor, move_constructor)]
#[byte_size(24)]
pub struct Pair {
    #[offset(0)]
    #[byte_size(12)]
    pub a: Tracked,
    #[offset(12)]
    #[byte_size(12)]
    pub b: Tracked,
}
pub fn forward_pack_into_ctor_8(__return: Ptr<Pair>, args_0: Ptr<Tracked>, args_1: Ptr<Tracked>) {
    <Pair as ConstructibleFrom<(LvalueRef<Tracked>, RvalueRef<Tracked>)>>::constructor(
        __return.clone(),
        (
            LvalueRef::bind((args_0).clone()),
            RvalueRef::bind((args_1).clone()),
        ),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ forward_pack_4() }) == 0));
    object!(a, Tracked, (i32,), (1,));
    assert!((({ forward_pack_5(a.as_pointer(),) }) == (Overload_kLvalueOverload as i32)));
    assert!(({ (*a.borrow()).v } == 1));
    assert!(
        (({
            let _args: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            <Tracked as ConstructibleFrom<(i32,)>>::constructor(_args.as_pointer(), (2,));
            forward_pack_6(_args.as_pointer())
        }) == (Overload_kRvalueOverload as i32))
    );
    let i: Value<i32> = Rc::new(RefCell::new(3));
    assert!(
        (({
            let _args_1: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            <Tracked as ConstructibleFrom<(i32,)>>::constructor(_args_1.as_pointer(), (4,));
            let _args_3: Value<i32> = Rc::new(RefCell::new(5));
            forward_pack_7(
                a.as_pointer(),
                _args_1.as_pointer(),
                i.as_pointer(),
                _args_3.as_pointer(),
            )
        }) == 1234)
    );
    assert!(({ (*a.borrow()).v } == 1));
    assert!(({ ((*i.borrow()) == 3) }));
    object!(lhs, Tracked, (i32,), (6,));
    object!(p, Pair, |p| ({
        let _args_1: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        <Tracked as ConstructibleFrom<(i32,)>>::constructor(_args_1.as_pointer(), (7,));
        forward_pack_into_ctor_8(
            Ptr::clone(&p.clone()),
            lhs.as_pointer(),
            _args_1.as_pointer(),
        )
    }));
    assert!(({ (*p.borrow()).a.v } == 6));
    assert!(({ (*p.borrow()).a.copies } == 1));
    assert!(({ (*p.borrow()).b.v } == 7));
    assert!(({ (*p.borrow()).b.copies } == 0));
    assert!(({ (*p.borrow()).b.moves } == 1));
    assert!(({ (*lhs.borrow()).v } == 6));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
