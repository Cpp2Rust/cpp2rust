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
thread_local!(
    pub static made_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Key >>)]
#[constructor(constructor_3, RvalueRef<Key >)]
#[byte_size(4)]
pub struct Key {
    #[offset(0)]
    pub k: i32,
}
impl Key {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32) {
        field!(this, k).write(k);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Key>>) {
        let o = o.as_pointer();
        field!(this, k).write(o.with(|__s| __s.k));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Key>) {
        let o = o.as_pointer();
        field!(this, k).write(o.with(|__s| __s.k));
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Key>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.k) } < { o.with(|__s| __s.k) });
    }
}
operators!(
    Key,
    is_less = |__lhs, __rhs| {
        ({
            Key::operator_lt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn make_key_3(__return: Ptr<Key>, mut k: i32) {
    (*made_2.with(Value::clone).borrow_mut()).prefix_inc();
    Key::constructor_1(__return.clone(), k);
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut ok: bool = true;
    object!(m, (Map<Key, (Value<Key>, Value<i32>)>), |m| (m.clone())
        .write(Map::new()));
    object!(a, Key::constructor_1(1));
    object!(b, Key::constructor_1(2));
    object!(c, Key::constructor_1(3));
    match (a.as_pointer(),) {
        (__tmp_0,) => ({ (*m.borrow_mut()).subscript((__tmp_0), || 0_i32) }),
    }
    .write(10);
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == 1) as i32)) != 0 };
    match (b.as_pointer(),) {
        (__tmp_1,) => ({ (*m.borrow_mut()).subscript((__tmp_1), || 0_i32) }),
    }
    .write(20);
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    match (a.as_pointer(),) {
        (__tmp_2,) => ({ (*m.borrow_mut()).subscript((__tmp_2), || 0_i32) }),
    }
    .write(11);
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    {
        temporary!(__tmp_3: Value<BidirectionalIterator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((*(*{
                    let __v: Value<Ptr<(Value<Key>, Value<i32>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(
                        Indirection::indirection(
                            (temporary!(
                                __tmp_3,
                                (__tmp_3.as_pointer()).write((m.as_pointer()).with(
                                    |__m: &Map<Key, (Value<Key>, Value<i32>)>| {
                                        __m.find(&(a.as_pointer()))
                                    }
                                ))
                            ))
                            .bind_lvalue_const(),
                        )
                        .as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 11) as i32))
                != 0
        }
    };
    ok = {
        ((ok as i32)
            & (((({
                (*m.borrow())
                    .get(&(b.as_pointer()))
                    .expect("out of range!")
                    .borrow()
                    .1
                    .as_pointer()
            })
            .read())
                == 20) as i32))
            != 0
    };
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    {
        temporary!(__tmp_5: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_5,
            ({ make_key_3(__tmp_5.as_pointer(), 4,) })
        ),)
        {
            (__tmp_4,) => ({ (*m.borrow_mut()).subscript_move((__tmp_4), || 0_i32) }),
        }
        .write(40)
    };
    {
        temporary!(__tmp_7: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_7,
            ({ make_key_3(__tmp_7.as_pointer(), 4,) })
        ),)
        {
            (__tmp_6,) => ({ (*m.borrow_mut()).subscript_move((__tmp_6), || 0_i32) }),
        }
        .write(41)
    };
    ok = {
        ((ok as i32)
            & ((((made_2.with(|rc| *rc.borrow()) == 2) && (moves_1.with(|rc| *rc.borrow()) == 1))
                && (copies_0.with(|rc| *rc.borrow()) == 2)) as i32))
            != 0
    };
    match (c.as_pointer(),) {
        (__tmp_8,) => ({ (*m.borrow_mut()).subscript_move((__tmp_8), || 0_i32) }),
    }
    .write(30);
    match (c.as_pointer(),) {
        (__tmp_9,) => ({ (*m.borrow_mut()).subscript_move((__tmp_9), || 0_i32) }),
    }
    .write(31);
    ok = {
        ((ok as i32)
            & ((((moves_1.with(|rc| *rc.borrow()) == 2) && (copies_0.with(|rc| *rc.borrow()) == 2))
                && ({ (*c.borrow()).k } == 3)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (({
                let __v: Value<usize> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write((*m.borrow()).len());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            } == 4_usize) as i32))
            != 0
    };
    {
        temporary!(__tmp_11: Value<BidirectionalIterator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match ((*{
                let __v: Value<Ptr<(Value<Key>, Value<i32>)>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(
                    Indirection::indirection(
                        (temporary!(
                            __tmp_11,
                            (__tmp_11.as_pointer()).write(
                                (m.as_pointer())
                                    .with(|__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.begin())
                            )
                        ))
                        .bind_lvalue_const(),
                    )
                    .as_pointer(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
            .upgrade()
            .deref())
            .0
            .as_pointer(),)
            {
                (__tmp_10,) => ({ (*m.borrow_mut()).subscript((__tmp_10), || 0_i32) }),
            }
            .with_mut(|__v| *__v = *__v + 1)
        }
    };
    ok = {
        ((ok as i32)
            & (((copies_0.with(|rc| *rc.borrow()) == 2)
                && ((match (a.as_pointer(),) {
                    (__tmp_12,) => ({ (*m.borrow_mut()).subscript((__tmp_12), || 0_i32) }),
                }
                .read())
                    == 12)) as i32))
            != 0
    };
    let mut first: Ptr<Key> = {
        temporary!(__tmp_13: Value<BidirectionalIterator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((*{
            let __v: Value<Ptr<(Value<Key>, Value<i32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(
                Indirection::indirection(
                    (temporary!(
                        __tmp_13,
                        (__tmp_13.as_pointer()).write(
                            (m.as_pointer())
                                .with(|__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.begin())
                        )
                    ))
                    .bind_lvalue_const(),
                )
                .as_pointer(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
        .upgrade()
        .deref())
        .0
        .as_pointer())
    };
    {
        temporary!(__tmp_15: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_15,
            Key::constructor_1(__tmp_15.as_pointer(), 0)
        ),)
        {
            (__tmp_14,) => ({ (*m.borrow_mut()).subscript_move((__tmp_14), || 0_i32) }),
        }
        .write(0)
    };
    ok = { ((ok as i32) & ((moves_1.with(|rc| *rc.borrow()) == 3) as i32)) != 0 };
    {
        temporary!(__tmp_16: Value<BidirectionalIterator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (({
                    ((*{
                        let __v: Value<Ptr<(Value<Key>, Value<i32>)>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(
                            Indirection::indirection(
                                (temporary!(
                                    __tmp_16,
                                    (__tmp_16.as_pointer()).write((m.as_pointer()).with(
                                        |__m: &Map<Key, (Value<Key>, Value<i32>)>| {
                                            __m.find(&(a.as_pointer()))
                                        }
                                    ))
                                ))
                                .bind_lvalue_const(),
                            )
                            .as_pointer(),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                    .upgrade()
                    .deref())
                    .0
                    .as_pointer())
                } == { (first).clone() }) as i32))
                != 0
        }
    };
    object!(n, (Map<Key, (Value<Key>, Value<i32>)>), |n| {
        CopyConstructible::copy_constructor((n.clone()), (m.as_pointer()).bind_lvalue_const())
    });
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == (2 + 5)) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & ((({
                let __v: Value<usize> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write((*n.borrow()).len());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            } == 5_usize)
                && ((match (a.as_pointer(),) {
                    (__tmp_17,) => ({ (*n.borrow_mut()).subscript((__tmp_17), || 0_i32) }),
                }
                .read())
                    == 12)) as i32))
            != 0
    };
    {
        temporary!(__tmp_18: Value<BidirectionalIterator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<BidirectionalIterator<(Value<Key>, Value<i32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(
                (temporary!(
                    __tmp_18,
                    (__tmp_18.as_pointer()).write((m.as_pointer()).with(
                        |__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.find(&(a.as_pointer()))
                    ))
                ))
                .bind_parameter_object()
                .as_pointer()
                .with(|__it| Map::erase((m.as_pointer()), __it)),
            );
        }
    };
    ok = {
        ((ok as i32) & ((Map::erase_key((m.as_pointer()), &(b.as_pointer())) == 1_usize) as i32))
            != 0
    };
    ok = {
        ((ok as i32) & ((Map::erase_key((m.as_pointer()), &(b.as_pointer())) == 0_usize) as i32))
            != 0
    };
    {
        temporary!(__tmp_19: Value<BidirectionalIterator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & ((Map::erase_key(
                    (m.as_pointer()),
                    &((*{
                        let __v: Value<Ptr<(Value<Key>, Value<i32>)>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(
                            Indirection::indirection(
                                (temporary!(
                                    __tmp_19,
                                    (__tmp_19.as_pointer()).write((m.as_pointer()).with(
                                        |__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.begin()
                                    ))
                                ))
                                .bind_lvalue_const(),
                            )
                            .as_pointer(),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                    .upgrade()
                    .deref())
                    .0
                    .as_pointer()),
                ) == 1_usize) as i32))
                != 0
        }
    };
    ok = {
        ((ok as i32)
            & (((copies_0.with(|rc| *rc.borrow()) == 7) && (moves_1.with(|rc| *rc.borrow()) == 3))
                as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((({
                let __v: Value<usize> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write((*m.borrow()).len());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            } == 2_usize)
                && ({
                    let __v: Value<usize> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write((*n.borrow()).len());
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                } == 5_usize)) as i32))
            != 0
    };
    let mut sum: i32 = 0;
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<Key>, Value<i32>)>),
            |__begin1| (__begin1.clone()).write(
                (m.as_pointer()).with(|__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<Key>, Value<i32>)>),
            |__end1| (__end1.clone())
                .write((m.as_pointer()).with(|__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.end()))
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let entry: Ptr<(Value<Key>, Value<i32>)> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            sum += ({ { (*(*entry.upgrade().deref()).0.borrow()).k } } * {
                (*(*entry.upgrade().deref()).1.borrow())
            });
        }
    }
    ok = { ((ok as i32) & ((sum == ((3 * 31) + (4 * 41))) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & (((copies_0.with(|rc| *rc.borrow()) == 7) && (moves_1.with(|rc| *rc.borrow()) == 3))
                as i32))
            != 0
    };
    printf!(
        b"%d %d %d\n",
        copies_0.with(|rc| *rc.borrow()),
        moves_1.with(|rc| *rc.borrow()),
        made_2.with(|rc| *rc.borrow())
    );
    return if ok { 0 } else { 1 };
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
    let _ = made_2.with(|_| ());
}
