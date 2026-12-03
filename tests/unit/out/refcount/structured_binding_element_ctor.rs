extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(4)]
pub struct Elem {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<(i32,)> for Elem {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
    }
}
impl ConvertibleTo<Elem> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Elem {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Elem as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Elem> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Elem {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Elem as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Elem> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Elem {
    fn constructor(this: Ptr<Self>, (other,): (LvalueRef<Const<Elem>>,)) {
        let other = other.as_pointer();
        field!(this, v).write((other.with(|__s| __s.v) + 100));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyConstructible for Elem {}
impl ConvertibleTo<Elem> for LvalueRef<Const<Elem>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Elem {
    fn constructor(this: Ptr<Self>, (other,): (RvalueRef<Elem>,)) {
        let other = other.as_pointer();
        field!(this, v).write((other.with(|__s| __s.v) + 1000));
        field!(other, v).write(-1_i32);
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl MoveConstructible for Elem {}
impl ConvertibleTo<Elem> for RvalueRef<Elem> {}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Memberwise, Default,
)]
#[memberwise(copy_constructor, move_constructor)]
#[byte_size(8)]
pub struct Two {
    #[offset(0)]
    #[byte_size(4)]
    pub a: Elem,
    #[offset(4)]
    #[byte_size(4)]
    pub b: Elem,
}
pub fn make_two_2(__return: Ptr<Two>) {
    __return.write(Two {
        a: {
            let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
            <Elem as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (1,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        b: {
            let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
            <Elem as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (2,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    });
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<Two> = Rc::new(RefCell::new(Two {
        a: {
            let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
            <Elem as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (1,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        b: {
            let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
            <Elem as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (2,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    }));
    let mut base_copies: i32 = copies_0.with(|rc| *rc.borrow());
    let mut base_moves: i32 = moves_1.with(|rc| *rc.borrow());
    let __decomp_3: Value<Two> = Rc::new(RefCell::new({
        let __v: Value<Two> = Rc::new(RefCell::new(<Two>::zero_init()));
        ConvertibleTo::convert(
            <LvalueRef<Const<Two>>>::bind(t.as_pointer()),
            __v.as_pointer(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!((copies_0.with(|rc| *rc.borrow()) == (base_copies + 2)));
    assert!((moves_1.with(|rc| *rc.borrow()) == base_moves));
    assert!(({ (*__decomp_3.borrow()).a.v } == 101));
    assert!(({ (*__decomp_3.borrow()).b.v } == 102));
    let __decomp_4: Ptr<Two> = t.as_pointer();
    assert!((copies_0.with(|rc| *rc.borrow()) == (base_copies + 2)));
    assert!(({ (*__decomp_4.upgrade().deref()).a.v } == 1));
    field!(field!(__decomp_4, a), v).write(50);
    assert!(({ (*t.borrow()).a.v } == 50));
    let __decomp_5: Value<Two> = Rc::new(RefCell::new({
        let __v: Value<Two> = Rc::new(RefCell::new(<Two>::zero_init()));
        ConvertibleTo::convert(<RvalueRef<Two>>::bind(t.as_pointer()), __v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!((moves_1.with(|rc| *rc.borrow()) == (base_moves + 2)));
    assert!(({ (*__decomp_5.borrow()).a.v } == 1050));
    assert!(({ (*__decomp_5.borrow()).b.v } == 1002));
    assert!(({ (*t.borrow()).a.v } == -1_i32));
    let mut before_copies: i32 = copies_0.with(|rc| *rc.borrow());
    let mut before_moves: i32 = moves_1.with(|rc| *rc.borrow());
    let __decomp_6: Value<Two> = Rc::new(RefCell::new({
        let __v: Value<Two> = Rc::new(RefCell::new(<Two>::zero_init()));
        ({ make_two_2(Ptr::clone(&__v.as_pointer())) });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!((copies_0.with(|rc| *rc.borrow()) == before_copies));
    assert!((moves_1.with(|rc| *rc.borrow()) == before_moves));
    assert!(({ (*__decomp_6.borrow()).a.v } == 1));
    let p: Value<(Value<Elem>, Value<Elem>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __tmp_0: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
            <Elem as ConstructibleFrom<(i32,)>>::constructor(__tmp_0.as_pointer(), (7,));
            {
                let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
                <Elem as ConstructibleFrom<(RvalueRef<Elem>,)>>::constructor(
                    __v.as_pointer(),
                    (RvalueRef::bind(__tmp_0.as_pointer()),),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        })),
        Rc::new(RefCell::new({
            let __tmp_1: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
            <Elem as ConstructibleFrom<(i32,)>>::constructor(__tmp_1.as_pointer(), (8,));
            {
                let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
                <Elem as ConstructibleFrom<(RvalueRef<Elem>,)>>::constructor(
                    __v.as_pointer(),
                    (RvalueRef::bind(__tmp_1.as_pointer()),),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        })),
    )));
    before_copies = copies_0.with(|rc| *rc.borrow());
    let __decomp_7: Value<(Value<Elem>, Value<Elem>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(copy_constructed((*p.borrow()).0.as_pointer()))),
        Rc::new(RefCell::new(copy_constructed((*p.borrow()).1.as_pointer()))),
    )));
    let x: Ptr<Elem> = ({ (*__decomp_7.borrow()).get_value::<0>().as_pointer() });
    let y: Ptr<Elem> = ({ (*__decomp_7.borrow()).get_value::<1>().as_pointer() });
    assert!((copies_0.with(|rc| *rc.borrow()) == (before_copies + 2)));
    assert!(({ (*x.upgrade().deref()).v } == ({ (*(*p.borrow()).0.borrow()).v } + 100)));
    assert!(({ (*y.upgrade().deref()).v } == ({ (*(*p.borrow()).1.borrow()).v } + 100)));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
