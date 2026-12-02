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
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    CopyAssignable,
    MoveAssignable,
    Swappable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct Key {
    #[offset(0)]
    pub k: i32,
}
impl CopyConstructible for Key {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<Key>) {
        field!((*this), k).write(o.with(|__s| __s.k));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl MoveConstructible for Key {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<Key>) {
        field!((*this), k).write(o.with(|__s| __s.k));
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CppLess for Key {
    fn less(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        KeyImpl::operator_lt(__lhs, __rhs.clone())
    }
}
impl CppEq for Key {
    fn equal(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        !(KeyImpl::operator_lt(__lhs, __rhs.clone()))
            && !(KeyImpl::operator_lt(__rhs, __lhs.clone()))
    }
}
impl Clone for Key {
    fn clone(&self) -> Self {
        let __src: Value<Key> = Rc::new(RefCell::new(Key { k: self.k.clone() }));
        let __v: Value<Key> = Rc::new(RefCell::new(<Key>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
pub fn make_key_3(this: Ptr<Key>, mut k: i32) {
    (*made_2.with(Value::clone).borrow_mut()).prefix_inc();
    KeyImpl::construct(&this, { k });
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut ok: bool = true;
    let m: Value<Map<Key, (Value<Key>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let a: Value<Key> = Rc::new(RefCell::new(<Key>::zero_init()));
    KeyImpl::construct(&a.as_pointer(), { 1 });
    let b: Value<Key> = Rc::new(RefCell::new(<Key>::zero_init()));
    KeyImpl::construct(&b.as_pointer(), { 2 });
    let c: Value<Key> = Rc::new(RefCell::new(<Key>::zero_init()));
    KeyImpl::construct(&c.as_pointer(), { 3 });
    match (a.as_pointer(),) {
        (__tmp_0,) => ({ (*m.borrow_mut()).subscript(__tmp_0, || 0_i32) }),
    }
    .write(10);
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == 1) as i32)) != 0 };
    match (b.as_pointer(),) {
        (__tmp_1,) => ({ (*m.borrow_mut()).subscript(__tmp_1, || 0_i32) }),
    }
    .write(20);
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    match (a.as_pointer(),) {
        (__tmp_2,) => ({ (*m.borrow_mut()).subscript(__tmp_2, || 0_i32) }),
    }
    .write(11);
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & (((*(*m
                .as_pointer()
                .with(|__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.find(&a.as_pointer()))
                .iter_deref()
                .upgrade()
                .deref())
            .1
            .borrow())
                == 11) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((({
                (*m.borrow())
                    .get(&b.as_pointer())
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
        let __tmp_4: Value<Key> = Rc::new(RefCell::new(<Key>::zero_init()));
        match ({
            ({ make_key_3(Ptr::clone(&__tmp_4.as_pointer()), 4) });
            __tmp_4.as_pointer()
        },)
        {
            (__tmp_3,) => {
                ({
                    (*m.borrow_mut()).subscript_move(
                        (__tmp_3).clone(),
                        |__k| cpp_move!(__k),
                        || 0_i32,
                    )
                })
            }
        }
        .write(40)
    };
    {
        let __tmp_6: Value<Key> = Rc::new(RefCell::new(<Key>::zero_init()));
        match ({
            ({ make_key_3(Ptr::clone(&__tmp_6.as_pointer()), 4) });
            __tmp_6.as_pointer()
        },)
        {
            (__tmp_5,) => {
                ({
                    (*m.borrow_mut()).subscript_move(
                        (__tmp_5).clone(),
                        |__k| cpp_move!(__k),
                        || 0_i32,
                    )
                })
            }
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
        (__tmp_7,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_7, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(30);
    match (c.as_pointer(),) {
        (__tmp_8,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_8, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(31);
    ok = {
        ((ok as i32)
            & ((((moves_1.with(|rc| *rc.borrow()) == 2) && (copies_0.with(|rc| *rc.borrow()) == 2))
                && ({ (*c.borrow()).k } == 3)) as i32))
            != 0
    };
    ok = { ((ok as i32) & (((*m.borrow()).len() == 4_usize) as i32)) != 0 };
    {
        match ((*m
            .as_pointer()
            .with(|__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.begin())
            .iter_deref()
            .upgrade()
            .deref())
        .0
        .as_pointer(),)
        {
            (__tmp_9,) => ({ (*m.borrow_mut()).subscript(__tmp_9, || 0_i32) }),
        }
        .with_mut(|__v| *__v = *__v + 1)
    };
    ok = {
        ((ok as i32)
            & (((copies_0.with(|rc| *rc.borrow()) == 2)
                && ((match (a.as_pointer(),) {
                    (__tmp_10,) => ({ (*m.borrow_mut()).subscript(__tmp_10, || 0_i32) }),
                }
                .read())
                    == 12)) as i32))
            != 0
    };
    let mut first: Ptr<Key> = ((*m
        .as_pointer()
        .with(|__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.begin())
        .iter_deref()
        .upgrade()
        .deref())
    .0
    .as_pointer());
    {
        let __tmp_12: Value<Key> = Rc::new(RefCell::new(<Key>::zero_init()));
        match ({
            KeyImpl::construct(&__tmp_12.as_pointer(), { 0 });
            __tmp_12.as_pointer()
        },)
        {
            (__tmp_11,) => {
                ({
                    (*m.borrow_mut()).subscript_move(
                        (__tmp_11).clone(),
                        |__k| cpp_move!(__k),
                        || 0_i32,
                    )
                })
            }
        }
        .write(0)
    };
    ok = { ((ok as i32) & ((moves_1.with(|rc| *rc.borrow()) == 3) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & (({
                ((*m.as_pointer()
                    .with(|__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.find(&a.as_pointer()))
                    .iter_deref()
                    .upgrade()
                    .deref())
                .0
                .as_pointer())
            } == { (first).clone() }) as i32))
            != 0
    };
    let n: Value<Map<Key, (Value<Key>, Value<i32>)>> = Rc::new(RefCell::new((*m.borrow()).clone()));
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == (2 + 5)) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & ((((*n.borrow()).len() == 5_usize)
                && ((match (a.as_pointer(),) {
                    (__tmp_13,) => ({ (*n.borrow_mut()).subscript(__tmp_13, || 0_i32) }),
                }
                .read())
                    == 12)) as i32))
            != 0
    };
    Map::erase(
        m.as_pointer(),
        &m.as_pointer()
            .with(|__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.find(&a.as_pointer())),
    );
    ok = {
        ((ok as i32) & ((Map::erase_key(m.as_pointer(), &b.as_pointer()) == 1_usize) as i32)) != 0
    };
    ok = {
        ((ok as i32) & ((Map::erase_key(m.as_pointer(), &b.as_pointer()) == 0_usize) as i32)) != 0
    };
    ok = {
        ((ok as i32)
            & ((Map::erase_key(
                m.as_pointer(),
                &(*m.as_pointer()
                    .with(|__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.begin())
                    .iter_deref()
                    .upgrade()
                    .deref())
                .0
                .as_pointer(),
            ) == 1_usize) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((copies_0.with(|rc| *rc.borrow()) == 7) && (moves_1.with(|rc| *rc.borrow()) == 3))
                as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((((*m.borrow()).len() == 2_usize) && ((*n.borrow()).len() == 5_usize)) as i32))
            != 0
    };
    let mut sum: i32 = 0;
    'loop_: for entry in IterRange::new(
        m.as_pointer()
            .with(|__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.begin()),
        m.as_pointer()
            .with(|__m: &Map<Key, (Value<Key>, Value<i32>)>| __m.end()),
    ) {
        let entry: Ptr<(Value<Key>, Value<i32>)> = entry.iter_deref();
        sum += ({ { (*(*entry.upgrade().deref()).0.borrow()).k } } * {
            (*(*entry.upgrade().deref()).1.borrow())
        });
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
pub trait KeyImpl {
    fn construct(&self, k: i32);
    fn operator_lt(&self, o: Ptr<Key>) -> bool;
}
impl KeyImpl for Ptr<Key> {
    fn construct(&self, mut k: i32) {
        field!((*self), k).write(k);
    }
    fn operator_lt(&self, o: Ptr<Key>) -> bool {
        return ({ (*self).with(|__s| __s.k) } < { o.with(|__s| __s.k) });
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
    let _ = made_2.with(|_| ());
}
