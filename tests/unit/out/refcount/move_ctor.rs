extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<(i32,)> for MoveOnly {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
    }
}
impl ConvertibleTo<MoveOnly> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for MoveOnly {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <MoveOnly as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<MoveOnly> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for MoveOnly {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <MoveOnly as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<MoveOnly> for RvalueRef<i32> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for MoveOnly {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<MoveOnly>,)) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveConstructible for MoveOnly {}
impl ConvertibleTo<MoveOnly> for RvalueRef<MoveOnly> {}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible)]
#[byte_size(4)]
pub struct ConstMove {
    #[offset(0)]
    pub mark: i32,
}
impl ConstructibleFrom<()> for ConstMove {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, mark).write(0);
    }
}
impl ConstructibleFrom<(RvalueRef<ConstMove>,)> for ConstMove {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<ConstMove>,)) {
        let o = o.as_pointer();
        field!(this, mark).write((o.with(|__s| __s.mark) + 1));
    }
}
impl ConvertibleTo<ConstMove> for RvalueRef<ConstMove> {}
impl ConstructibleFrom<(RvalueRef<Const<ConstMove>>,)> for ConstMove {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<Const<ConstMove>>,)) {
        let o = o.as_pointer();
        field!(this, mark).write((o.with(|__s| __s.mark) + 10));
    }
}
impl ConvertibleTo<ConstMove> for RvalueRef<Const<ConstMove>> {}
impl Default for ConstMove {
    fn default() -> Self {
        {
            {
                let __v: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::zero_init()));
                <ConstMove as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(12)]
pub struct ThrowingMove {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl ConstructibleFrom<(i32,)> for ThrowingMove {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
}
impl ConvertibleTo<ThrowingMove> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for ThrowingMove {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <ThrowingMove as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<ThrowingMove> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for ThrowingMove {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <ThrowingMove as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<ThrowingMove> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for ThrowingMove {
    fn constructor(this: Ptr<Self>, (o,): (LvalueRef<Const<ThrowingMove>>,)) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write((o.with(|__s| __s.copies) + 1));
        field!(this, moves).write(o.with(|__s| __s.moves));
    }
}
impl CopyConstructible for ThrowingMove {}
impl ConvertibleTo<ThrowingMove> for LvalueRef<Const<ThrowingMove>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for ThrowingMove {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<ThrowingMove>,)) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write(o.with(|__s| __s.copies));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
impl MoveConstructible for ThrowingMove {}
impl ConvertibleTo<ThrowingMove> for RvalueRef<ThrowingMove> {}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(12)]
pub struct NoexceptMove {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl ConstructibleFrom<(i32,)> for NoexceptMove {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
}
impl ConvertibleTo<NoexceptMove> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for NoexceptMove {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <NoexceptMove as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<NoexceptMove> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for NoexceptMove {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <NoexceptMove as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<NoexceptMove> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for NoexceptMove {
    fn constructor(this: Ptr<Self>, (o,): (LvalueRef<Const<NoexceptMove>>,)) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write((o.with(|__s| __s.copies) + 1));
        field!(this, moves).write(o.with(|__s| __s.moves));
    }
}
impl CopyConstructible for NoexceptMove {}
impl ConvertibleTo<NoexceptMove> for LvalueRef<Const<NoexceptMove>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for NoexceptMove {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<NoexceptMove>,)) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write(o.with(|__s| __s.copies));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
impl MoveConstructible for NoexceptMove {}
impl ConvertibleTo<NoexceptMove> for RvalueRef<NoexceptMove> {}
pub fn by_value_0(m: Ptr<MoveOnly>) -> i32 {
    return m.with(|__s| __s.v);
}
pub fn make_1(__return: Ptr<MoveOnly>, mut v: i32) {
    object!(m, MoveOnly, (i32,), (v,));
    ConvertibleTo::convert(
        <RvalueRef<MoveOnly>>::bind(m.as_pointer()),
        __return.clone(),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, MoveOnly, (i32,), (1,));
    object!(b, MoveOnly, RvalueRef::bind(a.as_pointer()));
    assert!(({ (*b.borrow()).v } == 1));
    assert!(({ (*a.borrow()).v } == 0));
    object!(c, MoveOnly = <RvalueRef<MoveOnly>>::bind(b.as_pointer()));
    assert!(({ (*c.borrow()).v } == 1));
    assert!(({ (*b.borrow()).v } == 0));
    object!(d, MoveOnly, RvalueRef::bind(c.as_pointer()));
    assert!(({ (*d.borrow()).v } == 1));
    assert!(({ (*c.borrow()).v } == 0));
    object!(e, MoveOnly, |e| ({ make_1(Ptr::clone(&e.clone()), 5,) }));
    assert!(({ (*e.borrow()).v } == 5));
    assert!(
        (({
            let _m: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
            <MoveOnly as ConstructibleFrom<(i32,)>>::constructor(_m.as_pointer(), (6,));
            by_value_0(_m.as_pointer())
        }) == 6)
    );
    assert!(
        (({
            let _m: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
            <MoveOnly as ConstructibleFrom<(RvalueRef<MoveOnly>,)>>::constructor(
                _m.as_pointer(),
                (RvalueRef::bind(e.as_pointer()),),
            );
            by_value_0(_m.as_pointer())
        }) == 5)
    );
    assert!(({ (*e.borrow()).v } == 0));
    let vec_: Value<Vec<MoveOnly>> = Rc::new(RefCell::new(Vec::new()));
    {
        let __tmp_1: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        match ({
            <MoveOnly as ConstructibleFrom<(i32,)>>::constructor(__tmp_1.as_pointer(), (7,));
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => MoveConstructible::push_moved(&vec_.as_pointer(), (__tmp_0).clone()),
        }
    };
    object!(f, MoveOnly, (i32,), (8,));
    MoveConstructible::push_moved(&vec_.as_pointer(), f.as_pointer());
    assert!(({ (*vec_.borrow())[0_usize].v } == 7) && ({ (*vec_.borrow())[1_usize].v } == 8));
    assert!(({ (*f.borrow()).v } == 0));
    object!(m, ConstMove);
    object!(
        m1,
        ConstMove,
        (RvalueRef<ConstMove>,),
        (RvalueRef::bind(m.as_pointer()),)
    );
    object!(cm, ConstMove);
    object!(
        m2,
        ConstMove,
        (RvalueRef<Const<ConstMove>>,),
        (RvalueRef::bind(cm.as_pointer()),)
    );
    assert!(({ (*m1.borrow()).mark } == 1));
    assert!(({ (*m2.borrow()).mark } == 10));
    object!(t, ThrowingMove, (i32,), (1,));
    object!(t1, ThrowingMove, LvalueRef::bind(t.as_pointer()));
    assert!(({ (*t1.borrow()).v } == 1));
    assert!(({ (*t1.borrow()).copies } == 1));
    assert!(({ (*t1.borrow()).moves } == 0));
    assert!(({ (*t.borrow()).v } == 1));
    object!(n, NoexceptMove, (i32,), (2,));
    object!(n1, NoexceptMove, RvalueRef::bind(n.as_pointer()));
    assert!(({ (*n1.borrow()).v } == 2));
    assert!(({ (*n1.borrow()).copies } == 0));
    assert!(({ (*n1.borrow()).moves } == 1));
    assert!(({ (*n.borrow()).v } == 0));
    object!(g, MoveOnly, (i32,), (3,));
    object!(g1, MoveOnly, RvalueRef::bind(g.as_pointer()));
    assert!(({ (*g1.borrow()).v } == 3));
    assert!(({ (*g.borrow()).v } == 0));
    let nv: Value<Vec<NoexceptMove>> = Rc::new(RefCell::new(Vec::new()));
    {
        let __tmp_3: Value<NoexceptMove> = Rc::new(RefCell::new(<NoexceptMove>::zero_init()));
        match ({
            <NoexceptMove as ConstructibleFrom<(i32,)>>::constructor(__tmp_3.as_pointer(), (4,));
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
