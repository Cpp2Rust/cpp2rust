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
#[derive(TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Elem >>)]
#[constructor(constructor_3, RvalueRef<Elem >)]
#[byte_size(4)]
pub struct Elem {
    #[offset(0)]
    pub v: i32,
}
impl Elem {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<Elem>>) {
        let other = other.as_pointer();
        field!(this, v).write((other.with(|__s| __s.v) + 100));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<Elem>) {
        let other = other.as_pointer();
        field!(this, v).write((other.with(|__s| __s.v) + 1000));
        field!(other, v).write(-1_i32);
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise)]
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
impl Two {}
pub fn make_two_2(__return: Ptr<Two>) {
    {
        Elem::constructor_1(field_ptr!(__return.clone(), a), 1);
        Elem::constructor_1(field_ptr!(__return.clone(), b), 2);
    };
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(t, (Two), |t| {
        Elem::constructor_1(field_ptr!(t.clone(), a), 1);
        Elem::constructor_1(field_ptr!(t.clone(), b), 2);
    });
    let mut base_copies: i32 = copies_0.with(|rc| *rc.borrow());
    let mut base_moves: i32 = moves_1.with(|rc| *rc.borrow());
    object!(__decomp_3, (Two), |__decomp_3| {
        <Two as CopyConstructible>::copy_constructor(
            __decomp_3.clone(),
            LvalueRef::bind(t.as_pointer()),
        )
    });
    assert!((copies_0.with(|rc| *rc.borrow()) == (base_copies + 2)));
    assert!((moves_1.with(|rc| *rc.borrow()) == base_moves));
    assert!(({ (*__decomp_3.borrow()).a.v } == 101));
    assert!(({ (*__decomp_3.borrow()).b.v } == 102));
    let __decomp_4: Ptr<Two> = t.as_pointer();
    assert!((copies_0.with(|rc| *rc.borrow()) == (base_copies + 2)));
    assert!(({ (*__decomp_4.upgrade().deref()).a.v } == 1));
    field!(field!(__decomp_4, a), v).write(50);
    assert!(({ (*t.borrow()).a.v } == 50));
    object!(__decomp_5, (Two), |__decomp_5| {
        <Two as MoveConstructible>::move_constructor(
            __decomp_5.clone(),
            RvalueRef::bind(t.as_pointer()),
        )
    });
    assert!((moves_1.with(|rc| *rc.borrow()) == (base_moves + 2)));
    assert!(({ (*__decomp_5.borrow()).a.v } == 1050));
    assert!(({ (*__decomp_5.borrow()).b.v } == 1002));
    assert!(({ (*t.borrow()).a.v } == -1_i32));
    let mut before_copies: i32 = copies_0.with(|rc| *rc.borrow());
    let mut before_moves: i32 = moves_1.with(|rc| *rc.borrow());
    object!(__decomp_6, (Two), |__decomp_6| ({
        make_two_2(__decomp_6.clone())
    }));
    assert!((copies_0.with(|rc| *rc.borrow()) == before_copies));
    assert!((moves_1.with(|rc| *rc.borrow()) == before_moves));
    assert!(({ (*__decomp_6.borrow()).a.v } == 1));
    let p: Value<(Value<Elem>, Value<Elem>)> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<Elem > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Elem > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (
            Rc::new(RefCell::new(
                ({
                    let __v: Value<Elem> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Elem::constructor_3(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_0,
                            Elem::constructor_1(__tmp_0.as_pointer(), 7)
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            )),
            Rc::new(RefCell::new(
                ({
                    let __v: Value<Elem> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Elem::constructor_3(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_1,
                            Elem::constructor_1(__tmp_1.as_pointer(), 8)
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            )),
        )
    }));
    before_copies = copies_0.with(|rc| *rc.borrow());
    object!(__decomp_7, ((Value<Elem>, Value<Elem>)), |__decomp_7| {
        CopyConstructible::copy_constructor(
            (__decomp_7.clone()).with(|__p| __p.0.as_pointer()),
            (*p.borrow()).0.as_pointer().bind_lvalue_const(),
        );
        CopyConstructible::copy_constructor(
            (__decomp_7.clone()).with(|__p| __p.1.as_pointer()),
            (*p.borrow()).1.as_pointer().bind_lvalue_const(),
        );
    });
    let x: Ptr<Elem> = ({
        (*__decomp_7.borrow())
            .get_value::<0>()
            .as_pointer()
            .bind_rvalue()
    })
    .as_pointer();
    let y: Ptr<Elem> = ({
        (*__decomp_7.borrow())
            .get_value::<1>()
            .as_pointer()
            .bind_rvalue()
    })
    .as_pointer();
    assert!((copies_0.with(|rc| *rc.borrow()) == (before_copies + 2)));
    assert!(
        ({ (*x.upgrade().deref()).v }
            == (({ (*p.borrow()).0.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .with(|__s| __s.v)
                + 100))
    );
    assert!(
        ({ (*y.upgrade().deref()).v }
            == (({ (*p.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .with(|__s| __s.v)
                + 100))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
