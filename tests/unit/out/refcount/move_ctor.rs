extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default, Conversions,
)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRef<MoveOnly >)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl MoveOnly {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<MoveOnly>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, RvalueRef<ConstMove >)]
#[constructor(constructor_3, RvalueRef<Const<ConstMove >>)]
#[byte_size(4)]
pub struct ConstMove {
    #[offset(0)]
    pub mark: i32,
}
impl ConstMove {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, mark).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<ConstMove>) {
        let o = o.as_pointer();
        field!(this, mark).write((o.with(|__s| __s.mark) + 1));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Const<ConstMove>>) {
        let o = o.as_pointer();
        field!(this, mark).write((o.with(|__s| __s.mark) + 10));
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        {
            {
                let __v: Value<ConstMove> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ConstMove::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default, Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<ThrowingMove >>)]
#[constructor(constructor_3, RvalueRef<ThrowingMove >)]
#[byte_size(12)]
pub struct ThrowingMove {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl ThrowingMove {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<ThrowingMove>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write((o.with(|__s| __s.copies) + 1));
        field!(this, moves).write(o.with(|__s| __s.moves));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<ThrowingMove>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write(o.with(|__s| __s.copies));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default, Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<NoexceptMove >>)]
#[constructor(constructor_3, RvalueRef<NoexceptMove >)]
#[byte_size(12)]
pub struct NoexceptMove {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl NoexceptMove {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<NoexceptMove>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write((o.with(|__s| __s.copies) + 1));
        field!(this, moves).write(o.with(|__s| __s.moves));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<NoexceptMove>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write(o.with(|__s| __s.copies));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
pub fn by_value_0(m: ParameterObject<MoveOnly>) -> i32 {
    let m = m.as_pointer();
    return m.with(|__s| __s.v);
}
pub fn make_1(__return: Ptr<MoveOnly>, mut v: i32) {
    object!(m, MoveOnly::constructor_1(v));
    MoveOnly::constructor_3(__return.clone(), RvalueRef::bind(m.as_pointer()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, MoveOnly::constructor_1(1));
    object!(b, MoveOnly::constructor_3(RvalueRef::bind(a.as_pointer())));
    assert!(({ (*b.borrow()).v } == 1));
    assert!(({ (*a.borrow()).v } == 0));
    object!(c, MoveOnly::constructor_3(RvalueRef::bind(b.as_pointer())));
    assert!(({ (*c.borrow()).v } == 1));
    assert!(({ (*b.borrow()).v } == 0));
    object!(d, MoveOnly::constructor_3(RvalueRef::bind(c.as_pointer())));
    assert!(({ (*d.borrow()).v } == 1));
    assert!(({ (*c.borrow()).v } == 0));
    object!(e, MoveOnly, |e| ({ make_1(Ptr::clone(&e.clone()), 5,) }));
    assert!(({ (*e.borrow()).v } == 5));
    assert!(
        (({
            let _m: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            MoveOnly::constructor_1(_m.as_pointer(), 6);
            by_value_0(ParameterObject::bind(_m.as_pointer()))
        }) == 6)
    );
    assert!(
        (({
            let _m: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            MoveOnly::constructor_3(_m.as_pointer(), RvalueRef::bind(e.as_pointer()));
            by_value_0(ParameterObject::bind(_m.as_pointer()))
        }) == 5)
    );
    assert!(({ (*e.borrow()).v } == 0));
    let vec_: Value<Vec<MoveOnly>> = Rc::new(RefCell::new(Vec::new()));
    {
        let __tmp_1: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            MoveOnly::constructor_1(__tmp_1.as_pointer(), 7);
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => MoveConstructible::push_moved(&vec_.as_pointer(), (__tmp_0).clone()),
        }
    };
    object!(f, MoveOnly::constructor_1(8));
    MoveConstructible::push_moved(&vec_.as_pointer(), f.as_pointer());
    assert!(({ (*vec_.borrow())[0_usize].v } == 7) && ({ (*vec_.borrow())[1_usize].v } == 8));
    assert!(({ (*f.borrow()).v } == 0));
    object!(m, ConstMove::constructor_1());
    object!(
        m1,
        ConstMove::constructor_2(RvalueRef::bind(m.as_pointer()))
    );
    object!(cm, ConstMove::constructor_1());
    object!(
        m2,
        ConstMove::constructor_3(RvalueRef::bind(cm.as_pointer()))
    );
    assert!(({ (*m1.borrow()).mark } == 1));
    assert!(({ (*m2.borrow()).mark } == 10));
    object!(t, ThrowingMove::constructor_1(1));
    object!(
        t1,
        ThrowingMove::constructor_2(LvalueRef::bind(t.as_pointer()))
    );
    assert!(({ (*t1.borrow()).v } == 1));
    assert!(({ (*t1.borrow()).copies } == 1));
    assert!(({ (*t1.borrow()).moves } == 0));
    assert!(({ (*t.borrow()).v } == 1));
    object!(n, NoexceptMove::constructor_1(2));
    object!(
        n1,
        NoexceptMove::constructor_3(RvalueRef::bind(n.as_pointer()))
    );
    assert!(({ (*n1.borrow()).v } == 2));
    assert!(({ (*n1.borrow()).copies } == 0));
    assert!(({ (*n1.borrow()).moves } == 1));
    assert!(({ (*n.borrow()).v } == 0));
    object!(g, MoveOnly::constructor_1(3));
    object!(g1, MoveOnly::constructor_3(RvalueRef::bind(g.as_pointer())));
    assert!(({ (*g1.borrow()).v } == 3));
    assert!(({ (*g.borrow()).v } == 0));
    let nv: Value<Vec<NoexceptMove>> = Rc::new(RefCell::new(Vec::new()));
    {
        let __tmp_3: Value<NoexceptMove> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            NoexceptMove::constructor_1(__tmp_3.as_pointer(), 4);
            __tmp_3.as_pointer()
        },)
        {
            (__tmp_2,) => MoveConstructible::push_moved(&nv.as_pointer(), (__tmp_2).clone()),
        }
    };
    assert!(
        (({ (*nv.borrow())[0_usize].v } == 4) && ({ (*nv.borrow())[0_usize].moves } == 1))
            && ({ (*nv.borrow())[0_usize].copies } == 0)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
