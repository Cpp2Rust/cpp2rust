extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, MoveCtor, CppFrom, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl MoveOnly {
    pub fn new(this: Ptr<Self>, mut v: i32) {
        this.write(Self { v: v });
    }
    pub fn move_from(this: Ptr<Self>, o: Ptr<MoveOnly>) {
        this.write(Self {
            v: o.with(|__s| __s.v),
        });
        field!(o, v).write(0);
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg)]
#[byte_size(4)]
pub struct ConstMove {
    #[offset(0)]
    pub mark: i32,
}
impl ConstMove {
    pub fn new(this: Ptr<Self>) {
        this.write(Self { mark: 0 });
    }
    pub fn new_1(this: Ptr<Self>, o: Ptr<ConstMove>) {
        this.write(Self {
            mark: (o.with(|__s| __s.mark) + 1),
        });
    }
    pub fn new_2(this: Ptr<Self>, o: Ptr<ConstMove>) {
        this.write(Self {
            mark: (o.with(|__s| __s.mark) + 10),
        });
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        {
            {
                let __v: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::zero_init()));
                ConstMove::new(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, CppFrom, Default)]
#[cpp_from(i32, new, value)]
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
    pub fn new(this: Ptr<Self>, mut v: i32) {
        this.write(Self {
            v: v,
            copies: 0,
            moves: 0,
        });
    }
    pub fn copy_from(this: Ptr<Self>, o: Ptr<ThrowingMove>) {
        this.write(Self {
            v: o.with(|__s| __s.v),
            copies: (o.with(|__s| __s.copies) + 1),
            moves: o.with(|__s| __s.moves),
        });
    }
    pub fn move_from(this: Ptr<Self>, o: Ptr<ThrowingMove>) {
        this.write(Self {
            v: o.with(|__s| __s.v),
            copies: o.with(|__s| __s.copies),
            moves: (o.with(|__s| __s.moves) + 1),
        });
        field!(o, v).write(0);
    }
}
impl Clone for ThrowingMove {
    fn clone(&self) -> Self {
        let __src: Value<ThrowingMove> = Rc::new(RefCell::new(ThrowingMove {
            v: self.v.clone(),
            copies: self.copies.clone(),
            moves: self.moves.clone(),
        }));
        let __v: Value<ThrowingMove> = Rc::new(RefCell::new(<ThrowingMove>::zero_init()));
        ThrowingMove::copy_from(__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, CppFrom, Default)]
#[cpp_from(i32, new, value)]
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
    pub fn new(this: Ptr<Self>, mut v: i32) {
        this.write(Self {
            v: v,
            copies: 0,
            moves: 0,
        });
    }
    pub fn copy_from(this: Ptr<Self>, o: Ptr<NoexceptMove>) {
        this.write(Self {
            v: o.with(|__s| __s.v),
            copies: (o.with(|__s| __s.copies) + 1),
            moves: o.with(|__s| __s.moves),
        });
    }
    pub fn move_from(this: Ptr<Self>, o: Ptr<NoexceptMove>) {
        this.write(Self {
            v: o.with(|__s| __s.v),
            copies: o.with(|__s| __s.copies),
            moves: (o.with(|__s| __s.moves) + 1),
        });
        field!(o, v).write(0);
    }
}
impl Clone for NoexceptMove {
    fn clone(&self) -> Self {
        let __src: Value<NoexceptMove> = Rc::new(RefCell::new(NoexceptMove {
            v: self.v.clone(),
            copies: self.copies.clone(),
            moves: self.moves.clone(),
        }));
        let __v: Value<NoexceptMove> = Rc::new(RefCell::new(<NoexceptMove>::zero_init()));
        NoexceptMove::copy_from(__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
pub fn by_value_0(mut m: MoveOnly) -> i32 {
    return m.v;
}
pub fn make_1(mut v: i32) -> MoveOnly {
    let m: Value<MoveOnly> = Rc::new(RefCell::new({
        let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnly::new(__v.as_pointer(), { v });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    return {
        let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnly::move_from(__v.as_pointer(), { m.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<MoveOnly> = Rc::new(RefCell::new({
        let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnly::new(__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let b: Value<MoveOnly> = Rc::new(RefCell::new({
        let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnly::move_from(__v.as_pointer(), { a.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(({ ({ (*b.borrow()).v } == 1) }));
    assert!(({ ({ (*a.borrow()).v } == 0) }));
    let c: Value<MoveOnly> = Rc::new(RefCell::new({
        let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnly::move_from(__v.as_pointer(), { b.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(({ ({ (*c.borrow()).v } == 1) }));
    assert!(({ ({ (*b.borrow()).v } == 0) }));
    let mut d: MoveOnly = {
        let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnly::move_from(__v.as_pointer(), { c.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((d.v == 1));
    assert!(({ ({ (*c.borrow()).v } == 0) }));
    let e: Value<MoveOnly> = Rc::new(RefCell::new(({ make_1(5) })));
    assert!(({ ({ (*e.borrow()).v } == 5) }));
    assert!(
        (({
            by_value_0({
                let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
                MoveOnly::new(__v.as_pointer(), { 6 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 6)
    );
    assert!(
        (({
            by_value_0({
                let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
                MoveOnly::move_from(__v.as_pointer(), { e.as_pointer() });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 5)
    );
    assert!(({ ({ (*e.borrow()).v } == 0) }));
    let mut vec_: Vec<MoveOnly> = Vec::new();
    {
        let __a1 = {
            let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
            MoveOnly::new(__v.as_pointer(), { 7 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        vec_.push(__a1)
    };
    let f: Value<MoveOnly> = Rc::new(RefCell::new({
        let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnly::new(__v.as_pointer(), { 8 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    {
        let __a1 = {
            let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
            MoveOnly::move_from(__v.as_pointer(), { f.as_pointer() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        vec_.push(__a1)
    };
    assert!((vec_[0_usize].v == 7) && (vec_[1_usize].v == 8));
    assert!(({ ({ (*f.borrow()).v } == 0) }));
    let m: Value<ConstMove> = Rc::new(RefCell::new({
        let __v: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::zero_init()));
        ConstMove::new(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut m1: ConstMove = {
        let __v: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::zero_init()));
        ConstMove::new_1(__v.as_pointer(), { m.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    let cm: Value<ConstMove> = Rc::new(RefCell::new({
        let __v: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::zero_init()));
        ConstMove::new(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut m2: ConstMove = {
        let __v: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::zero_init()));
        ConstMove::new_2(__v.as_pointer(), { cm.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((m1.mark == 1));
    assert!((m2.mark == 10));
    let t: Value<ThrowingMove> = Rc::new(RefCell::new({
        let __v: Value<ThrowingMove> = Rc::new(RefCell::new(<ThrowingMove>::zero_init()));
        ThrowingMove::new(__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut t1: ThrowingMove = {
        let __v: Value<ThrowingMove> = Rc::new(RefCell::new(<ThrowingMove>::zero_init()));
        ThrowingMove::copy_from(__v.as_pointer(), { t.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((t1.v == 1));
    assert!((t1.copies == 1));
    assert!((t1.moves == 0));
    assert!(({ ({ (*t.borrow()).v } == 1) }));
    let n: Value<NoexceptMove> = Rc::new(RefCell::new({
        let __v: Value<NoexceptMove> = Rc::new(RefCell::new(<NoexceptMove>::zero_init()));
        NoexceptMove::new(__v.as_pointer(), { 2 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut n1: NoexceptMove = {
        let __v: Value<NoexceptMove> = Rc::new(RefCell::new(<NoexceptMove>::zero_init()));
        NoexceptMove::move_from(__v.as_pointer(), { n.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((n1.v == 2));
    assert!((n1.copies == 0));
    assert!((n1.moves == 1));
    assert!(({ ({ (*n.borrow()).v } == 0) }));
    let g: Value<MoveOnly> = Rc::new(RefCell::new({
        let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnly::new(__v.as_pointer(), { 3 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut g1: MoveOnly = {
        let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnly::move_from(__v.as_pointer(), { g.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((g1.v == 3));
    assert!(({ ({ (*g.borrow()).v } == 0) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
