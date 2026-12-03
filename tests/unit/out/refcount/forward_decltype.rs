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
pub fn forward_by_decltype_2(x: Ptr<Tracked>) -> Overload {
    return ({ chosen_overload_0((x).clone()) });
}
pub fn forward_by_decltype_3(x: Ptr<Tracked>) -> Overload {
    return ({ chosen_overload_1((x).clone()) });
}
pub fn forward_abbreviated_4(x: Ptr<Tracked>) -> Overload {
    return ({ chosen_overload_0((x).clone()) });
}
pub fn forward_abbreviated_5(x: Ptr<Tracked>) -> Overload {
    return ({ chosen_overload_1((x).clone()) });
}
pub fn forward_abbreviated_pack_6(args_0: Ptr<Tracked>, args_1: Ptr<Tracked>) -> i32 {
    return ({ (({ chosen_overload_0((args_0).clone()) }) as i32) } + {
        (({ chosen_overload_1((args_1).clone()) }) as i32)
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Tracked, (i32,), (3,));
    assert!(
        ((({ forward_by_decltype_2(a.as_pointer(),) }) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*a.borrow()).v } == 3));
    assert!(
        ((({
            let _x: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            <Tracked as ConstructibleFrom<(i32,)>>::constructor(_x.as_pointer(), (4,));
            forward_by_decltype_3(_x.as_pointer())
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    object!(b, Tracked, (i32,), (5,));
    assert!(
        ((({ forward_abbreviated_4(b.as_pointer(),) }) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*b.borrow()).v } == 5));
    assert!(
        ((({
            let _x: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            <Tracked as ConstructibleFrom<(i32,)>>::constructor(_x.as_pointer(), (6,));
            forward_abbreviated_5(_x.as_pointer())
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    object!(c, Tracked, (i32,), (7,));
    assert!(
        (({
            let _args_1: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            <Tracked as ConstructibleFrom<(i32,)>>::constructor(_args_1.as_pointer(), (8,));
            forward_abbreviated_pack_6(c.as_pointer(), _args_1.as_pointer())
        }) == ((Overload_kLvalueOverload as i32) + (Overload_kRvalueOverload as i32)))
    );
    assert!(({ (*c.borrow()).v } == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
