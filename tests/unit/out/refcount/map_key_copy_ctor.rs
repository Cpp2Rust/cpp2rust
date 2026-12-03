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
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(4)]
pub struct Key {
    #[offset(0)]
    pub k: i32,
}
impl Key {
    pub fn operator_lt(this: Ptr<Self>, o: Ptr<Key>) -> bool {
        return ({ this.with(|__s| __s.k) } < { o.with(|__s| __s.k) });
    }
}
impl ConstructibleFrom<(i32,)> for Key {
    fn constructor(this: Ptr<Self>, (mut k,): (i32,)) {
        field!(this, k).write(k);
    }
}
impl ConvertibleTo<Key> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Key {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Key as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Key> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Key {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Key as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Key> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Key {
    fn constructor(this: Ptr<Self>, (o,): (LvalueRef<Const<Key>>,)) {
        let o = o.as_pointer();
        field!(this, k).write(o.with(|__s| __s.k));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyConstructible for Key {}
impl ConvertibleTo<Key> for LvalueRef<Const<Key>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Key {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<Key>,)) {
        let o = o.as_pointer();
        field!(this, k).write(o.with(|__s| __s.k));
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl MoveConstructible for Key {}
impl ConvertibleTo<Key> for RvalueRef<Key> {}
impl CppLess for Key {
    fn less(this: Ptr<Self>, o: Ptr<Self>) -> bool {
        Key::operator_lt(this.clone(), o.clone())
    }
}
pub fn make_key_3(__return: Ptr<Key>, mut k: i32) {
    (*made_2.with(Value::clone).borrow_mut()).prefix_inc();
    <Key as ConstructibleFrom<(i32,)>>::constructor(__return.clone(), (k,));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut ok: bool = true;
    let m: Value<Map<Key, (Value<Key>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    object!(a, Key, (i32,), (1,));
    object!(b, Key, (i32,), (2,));
    object!(c, Key, (i32,), (3,));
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
            <Key as ConstructibleFrom<(i32,)>>::constructor(__tmp_12.as_pointer(), (0,));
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
    let n: Value<Map<Key, (Value<Key>, Value<i32>)>> =
        Rc::new(RefCell::new(copy_constructed(m.as_pointer())));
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
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
    let _ = made_2.with(|_| ());
}
