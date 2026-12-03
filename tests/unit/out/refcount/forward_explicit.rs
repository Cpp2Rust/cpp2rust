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
pub fn copy_or_move_into_param_4(__return: Ptr<Tracked>, t: Ptr<Tracked>) {
    ConvertibleTo::convert(<RvalueRef<Tracked>>::bind((t).clone()), __return.clone());
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Tracked, (i32,), (5,));
    assert!(
        ((({ chosen_overload_0(a.as_pointer(),) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*a.borrow()).v } == 5));
    assert!(
        ((({ chosen_overload_1(a.as_pointer(),) }) as i32) == (Overload_kRvalueOverload as i32))
    );
    assert!(({ (*a.borrow()).v } == 5));
    object!(b, Tracked, (i32,), (6,));
    object!(moved, Tracked, |moved| ({
        let _t: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        <Tracked as ConstructibleFrom<(RvalueRef<Tracked>,)>>::constructor(
            _t.as_pointer(),
            (RvalueRef::bind(b.as_pointer()),),
        );
        copy_or_move_into_param_4(Ptr::clone(&moved.clone()), _t.as_pointer())
    }));
    assert!(({ (*moved.borrow()).v } == 6));
    assert!(({ (*moved.borrow()).copies } == 0));
    assert!(({ (*moved.borrow()).moves } == 2));
    assert!(({ (*b.borrow()).v } == 0));
    object!(c, Tracked, (i32,), (7,));
    object!(copied, Tracked, |copied| ({
        let _t: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        <Tracked as ConstructibleFrom<(LvalueRef<Const<Tracked>>,)>>::constructor(
            _t.as_pointer(),
            (LvalueRef::bind(c.as_pointer()),),
        );
        copy_or_move_into_param_4(Ptr::clone(&copied.clone()), _t.as_pointer())
    }));
    assert!(({ (*copied.borrow()).v } == 7));
    assert!(({ (*copied.borrow()).copies } == 1));
    assert!(({ (*copied.borrow()).moves } == 1));
    assert!(({ (*c.borrow()).v } == 7));
    let i: Value<i32> = Rc::new(RefCell::new(8));
    assert!(
        ((({ chosen_overload_2(i.as_pointer(),) }) as i32) == (Overload_kIntLvalueOverload as i32))
    );
    assert!(
        ((({ chosen_overload_3(i.as_pointer(),) }) as i32) == (Overload_kIntRvalueOverload as i32))
    );
    assert!(
        ((({ chosen_overload_3(i.as_pointer(),) }) as i32) == (Overload_kIntRvalueOverload as i32))
    );
    assert!(({ ((*i.borrow()) == 8) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
