extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(copies_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Swappable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3, LvalueRef<Const<Tracked >>)]
#[constructor(constructor_4, RvalueRef<Tracked >)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
}
impl Tracked {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_4(this: Ptr<Self>, o: RvalueRef<Tracked>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
    }
}
impl CopyAssignable for Tracked {
    fn copy_assign(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) -> Ptr<Tracked> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return (this).clone();
    }
}
impl MoveAssignable for Tracked {
    fn move_assign(this: Ptr<Self>, o: RvalueRef<Tracked>) -> Ptr<Tracked> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        return (this).clone();
    }
}
impl Default for Tracked {
    fn default() -> Self {
        { Tracked { v: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: Tracked,
    #[offset(4)]
    #[byte_size(4)]
    pub y: Tracked,
}
impl Pair {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Pair {
    fn default() -> Self {
        {
            Pair {
                x: <Tracked>::default(),
                y: <Tracked>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(16)]
pub struct Arrays {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub a: Box<[Tracked]>,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(2)]
    pub b: Box<[Tracked]>,
}
impl Arrays {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Arrays {
    fn default() -> Self {
        {
            Arrays {
                a: (0..2)
                    .map(|_| <Tracked>::default())
                    .collect::<Box<[Tracked]>>(),
                b: (0..2)
                    .map(|_| <Tracked>::default())
                    .collect::<Box<[Tracked]>>(),
            }
        }
    }
}
thread_local!(
    pub static copy_only_copies_1: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(copy_only_copies_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static copy_only_dtors_2: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(copy_only_dtors_2.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(
    TypeTraits,
    CppRecord,
    DefaultConstructible,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Constructors,
)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<CopyOnly >>)]
#[byte_size(4)]
pub struct CopyOnly {
    #[offset(0)]
    pub v: i32,
}
impl CopyOnly {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<CopyOnly>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copy_only_copies_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for CopyOnly {
    fn destroy(this: Ptr<Self>) {
        (*copy_only_dtors_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for CopyOnly {
    fn copy_assign(this: Ptr<Self>, o: LvalueRef<Const<CopyOnly>>) -> Ptr<CopyOnly> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copy_only_copies_1.with(Value::clone).borrow_mut()).prefix_inc();
        return (this).clone();
    }
}
#[derive(TypeTraits, CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[byte_size(8)]
pub struct CopyOnlyPair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: CopyOnly,
    #[offset(4)]
    #[byte_size(4)]
    pub y: CopyOnly,
}
impl CopyOnlyPair {}
thread_local!(
    pub static moves_3: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(moves_3.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static move_assigns_4: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(move_assigns_4.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static moved_dtors_5: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(moved_dtors_5.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, DefaultConstructible, Swappable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Moved >>)]
#[constructor(constructor_3, RvalueRef<Moved >)]
#[byte_size(4)]
pub struct Moved {
    #[offset(0)]
    pub v: i32,
}
impl Moved {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Moved>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Moved>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*moves_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for Moved {
    fn copy_assign(this: Ptr<Self>, o: LvalueRef<Const<Moved>>) -> Ptr<Moved> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return (this).clone();
    }
}
impl MoveAssignable for Moved {
    fn move_assign(this: Ptr<Self>, o: RvalueRef<Moved>) -> Ptr<Moved> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*move_assigns_4.with(Value::clone).borrow_mut()).prefix_inc();
        return (this).clone();
    }
}
impl Destructible for Moved {
    fn destroy(this: Ptr<Self>) {
        (*moved_dtors_5.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[byte_size(8)]
pub struct MovedPair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: Moved,
    #[offset(4)]
    #[byte_size(4)]
    pub y: Moved,
}
impl MovedPair {}
pub fn swapped_once_6() -> bool {
    let mut ok: bool = ((moves_3.with(|rc| *rc.borrow()) == 1)
        && (move_assigns_4.with(|rc| *rc.borrow()) == 2))
        && (moved_dtors_5.with(|rc| *rc.borrow()) == 1);
    moves_3.with(|rc| {
        *rc.borrow_mut() = {
            move_assigns_4.with(|rc| {
                *rc.borrow_mut() = {
                    moved_dtors_5.with(|rc| *rc.borrow_mut() = 0);
                    moved_dtors_5.with(|rc| *rc.borrow())
                }
            });
            move_assigns_4.with(|rc| *rc.borrow())
        }
    });
    return ok;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Option<Value<i32>>,
}
impl Owner {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, p).write(None);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Tracked::constructor_2(1));
    object!(b, Tracked::constructor_2(2));
    Swappable::swap(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue(),
    );
    assert!(({ (*a.borrow()).v } == 2) && ({ (*b.borrow()).v } == 1));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let m1: Value<Map<i32, (Value<i32>, Value<Tracked>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m1 =
        std::mem::DropGuard::new(m1.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        temporary!(__tmp_0: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0, Tracked::constructor_2(__tmp_0.as_pointer(), 10));
            assign!(
                *match (temporary!(__tmp_2 = Rc::new(RefCell::new(1))),) {
                    (__tmp_1,) => {
                        ({
                            (*m1.borrow_mut())
                                .subscript_move(__tmp_1, || <Tracked>::default_constructed())
                        })
                    }
                } = RvalueRef(__tmp_0)
            )
        })
    };
    {
        temporary!(__tmp_3: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_3, Tracked::constructor_2(__tmp_3.as_pointer(), 20));
            assign!(
                *match (temporary!(__tmp_5 = Rc::new(RefCell::new(2))),) {
                    (__tmp_4,) => {
                        ({
                            (*m1.borrow_mut())
                                .subscript_move(__tmp_4, || <Tracked>::default_constructed())
                        })
                    }
                } = RvalueRef(__tmp_3)
            )
        })
    };
    let m2: Value<Map<i32, (Value<i32>, Value<Tracked>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m2 =
        std::mem::DropGuard::new(m2.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        temporary!(__tmp_6: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_6, Tracked::constructor_2(__tmp_6.as_pointer(), 30));
            assign!(
                *match (temporary!(__tmp_8 = Rc::new(RefCell::new(3))),) {
                    (__tmp_7,) => {
                        ({
                            (*m2.borrow_mut())
                                .subscript_move(__tmp_7, || <Tracked>::default_constructed())
                        })
                    }
                } = RvalueRef(__tmp_6)
            )
        })
    };
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        temporary!(__tmp_10: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Swappable::swap(
            (match (temporary!(__tmp_10 = Rc::new(RefCell::new(1))),) {
                (__tmp_9,) => {
                    ({
                        (*m1.borrow_mut())
                            .subscript_move(__tmp_9, || <Tracked>::default_constructed())
                    })
                }
            })
            .bind_lvalue(),
            (match (temporary!(__tmp_12 = Rc::new(RefCell::new(2))),) {
                (__tmp_11,) => {
                    ({
                        (*m1.borrow_mut())
                            .subscript_move(__tmp_11, || <Tracked>::default_constructed())
                    })
                }
            })
            .bind_lvalue(),
        )
    };
    {
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(__tmp_14 = Rc::new(RefCell::new(1))),) {
                (__tmp_13,) => {
                    ({
                        (*m1.borrow_mut())
                            .subscript_move(__tmp_13, || <Tracked>::default_constructed())
                    })
                }
            }
            .with(|__s| __s.v)
                == 20)
                && (match (temporary!(__tmp_16 = Rc::new(RefCell::new(2))),) {
                    (__tmp_15,) => {
                        ({
                            (*m1.borrow_mut())
                                .subscript_move(__tmp_15, || <Tracked>::default_constructed())
                        })
                    }
                }
                .with(|__s| __s.v)
                    == 10)
        )
    };
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    Swappable::swap(
        (m1.as_pointer()).bind_lvalue(),
        (m2.as_pointer()).bind_lvalue(),
    );
    {
        temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*m1.borrow()).len() == 1_usize)
                && (match (temporary!(__tmp_18 = Rc::new(RefCell::new(3))),) {
                    (__tmp_17,) => {
                        ({
                            (*m1.borrow_mut())
                                .subscript_move(__tmp_17, || <Tracked>::default_constructed())
                        })
                    }
                }
                .with(|__s| __s.v)
                    == 30)
        )
    };
    {
        temporary!(__tmp_20: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((*m2.borrow()).len() == 2_usize)
                && (match (temporary!(__tmp_20 = Rc::new(RefCell::new(1))),) {
                    (__tmp_19,) => {
                        ({
                            (*m2.borrow_mut())
                                .subscript_move(__tmp_19, || <Tracked>::default_constructed())
                        })
                    }
                }
                .with(|__s| __s.v)
                    == 20))
                && (match (temporary!(__tmp_22 = Rc::new(RefCell::new(2))),) {
                    (__tmp_21,) => {
                        ({
                            (*m2.borrow_mut())
                                .subscript_move(__tmp_21, || <Tracked>::default_constructed())
                        })
                    }
                }
                .with(|__s| __s.v)
                    == 10)
        )
    };
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let arr: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        Tracked::constructor_2(arr.as_pointer().decay().offset(0), 1);
        Tracked::constructor_2(arr.as_pointer().decay().offset(1), 2);
        Tracked::constructor_2(arr.as_pointer().decay().offset(2), 3);
    };
    Swappable::swap(
        (arr.decay().offset(0)).bind_lvalue(),
        (arr.decay().offset(2)).bind_lvalue(),
    );
    assert!(
        ({ (*arr.borrow())[(0) as usize].v } == 3) && ({ (*arr.borrow())[(2) as usize].v } == 1)
    );
    Swappable::swap(
        (arr.decay().offset(1)).bind_lvalue(),
        (arr.decay().offset(1)).bind_lvalue(),
    );
    assert!(({ (*arr.borrow())[(1) as usize].v } == 2));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(vec_, CxxVector<Tracked>, |vec_| {
        DefaultConstructible::default_constructor((vec_.clone()))
    });
    {
        temporary!(__tmp_23: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __init: Value<Tracked> = Rc::new(RefCell::new({
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(
                    __v.as_pointer(),
                    (temporary!(__tmp_23 = Rc::new(RefCell::new(4))).read()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                (vec_.as_pointer()).bind_lvalue(),
                (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
            )
        }
    };
    {
        temporary!(__tmp_24: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __init: Value<Tracked> = Rc::new(RefCell::new({
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(
                    __v.as_pointer(),
                    (temporary!(__tmp_24 = Rc::new(RefCell::new(5))).read()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                (vec_.as_pointer()).bind_lvalue(),
                (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
            )
        }
    };
    Swappable::swap(
        (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
    );
    assert!(
        (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 5)
            && (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.v)
                == 4)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let pairs: Value<Box<[Pair]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        {
            Tracked::constructor_2(field_ptr!(pairs.as_pointer().decay().offset(0), x), 6);
            Tracked::constructor_2(field_ptr!(pairs.as_pointer().decay().offset(0), y), 7);
        };
        {
            Tracked::constructor_2(field_ptr!(pairs.as_pointer().decay().offset(1), x), 8);
            Tracked::constructor_2(field_ptr!(pairs.as_pointer().decay().offset(1), y), 9);
        };
    };
    object!(p, Pair, |p| {
        Tracked::constructor_2(field_ptr!(p.clone(), x), 10);
        Tracked::constructor_2(field_ptr!(p.clone(), y), 11);
    });
    Swappable::swap(
        (field_ptr!(pairs.decay().offset(0), x)).bind_lvalue(),
        (field_ptr!(p.as_pointer(), y)).bind_lvalue(),
    );
    assert!(({ (*pairs.borrow())[(0) as usize].x.v } == 11) && ({ (*p.borrow()).y.v } == 6));
    Swappable::swap(
        (pairs.decay().offset(0)).bind_lvalue(),
        (pairs.decay().offset(1)).bind_lvalue(),
    );
    assert!(
        ({ (*pairs.borrow())[(0) as usize].x.v } == 8)
            && ({ (*pairs.borrow())[(1) as usize].x.v } == 11)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    Swappable::swap(
        (field_ptr!(p.as_pointer(), x)).bind_lvalue(),
        (field_ptr!(p.as_pointer(), y)).bind_lvalue(),
    );
    assert!(({ (*p.borrow()).x.v } == 6) && ({ (*p.borrow()).y.v } == 10));
    Swappable::swap(
        (field_ptr!(pairs.decay().offset(0), x)).bind_lvalue(),
        (field_ptr!(pairs.decay().offset(1), y)).bind_lvalue(),
    );
    assert!(
        ({ (*pairs.borrow())[(0) as usize].x.v } == 7)
            && ({ (*pairs.borrow())[(1) as usize].y.v } == 8)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let arrays: Value<Arrays> = Rc::new(RefCell::new(<Arrays>::default()));
    field!(array_elem!(arrays.as_pointer(), a, 0), v).write(1);
    field!(array_elem!(arrays.as_pointer(), b, 1), v).write(2);
    Swappable::swap(
        (array_field_ptr!(arrays.as_pointer(), a).offset((0) as isize)).bind_lvalue(),
        (array_field_ptr!(arrays.as_pointer(), b).offset((1) as isize)).bind_lvalue(),
    );
    assert!(
        (array_elem!(arrays.as_pointer(), a, 0).with(|__s| __s.v) == 2)
            && (array_elem!(arrays.as_pointer(), b, 1).with(|__s| __s.v) == 1)
    );
    Swappable::swap(
        (array_field_ptr!(arrays.as_pointer(), a).offset((0) as isize)).bind_lvalue(),
        (array_field_ptr!(arrays.as_pointer(), a).offset((1) as isize)).bind_lvalue(),
    );
    assert!(
        (array_elem!(arrays.as_pointer(), a, 0).with(|__s| __s.v) == 0)
            && (array_elem!(arrays.as_pointer(), a, 1).with(|__s| __s.v) == 2)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(grid, CxxVector<CxxVector<Tracked>>, |grid| {
        Constructor::constructor((grid.clone()), (2_usize,))
    });
    {
        temporary!(__tmp_25: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __init: Value<Tracked> = Rc::new(RefCell::new({
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(
                    __v.as_pointer(),
                    (temporary!(__tmp_25 = Rc::new(RefCell::new(1))).read()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                (CxxVector::element((grid.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
                (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
            )
        }
    };
    {
        temporary!(__tmp_26: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __init: Value<Tracked> = Rc::new(RefCell::new({
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(
                    __v.as_pointer(),
                    (temporary!(__tmp_26 = Rc::new(RefCell::new(2))).read()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                (CxxVector::element((grid.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
                (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
            )
        }
    };
    {
        temporary!(__tmp_27: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __init: Value<Tracked> = Rc::new(RefCell::new({
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(
                    __v.as_pointer(),
                    (temporary!(__tmp_27 = Rc::new(RefCell::new(3))).read()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                (CxxVector::element((grid.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
                (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
            )
        }
    };
    Swappable::swap(
        (CxxVector::element(
            (CxxVector::element((grid.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
            1_usize,
        ))
        .bind_lvalue(),
        (CxxVector::element(
            (CxxVector::element((grid.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
            0_usize,
        ))
        .bind_lvalue(),
    );
    assert!(
        (CxxVector::element(
            (CxxVector::element((grid.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
            1_usize
        )
        .with(|__s| __s.v)
            == 3)
            && (CxxVector::element(
                (CxxVector::element((grid.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
                0_usize
            )
            .with(|__s| __s.v)
                == 2)
    );
    Swappable::swap(
        (CxxVector::element((grid.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        (CxxVector::element((grid.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
    );
    assert!(
        (CxxVector::size(
            (CxxVector::element((grid.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue_const()
        ) == 1_usize)
            && (CxxVector::element(
                (CxxVector::element((grid.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
                0_usize
            )
            .with(|__s| __s.v)
                == 2)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let maps: Value<Box<[Map<i32, (Value<i32>, Value<Tracked>)>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| Map::new())
            .collect::<Box<[Map<i32, (Value<i32>, Value<Tracked>)>]>>(),
    ));
    let _dtor_maps =
        std::mem::DropGuard::new(maps.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        temporary!(__tmp_28: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_28, Tracked::constructor_2(__tmp_28.as_pointer(), 1));
            assign!(
                *match (temporary!(__tmp_30 = Rc::new(RefCell::new(1))),) {
                    (__tmp_29,) => {
                        ({
                            (*maps.borrow_mut())[(0) as usize]
                                .subscript_move(__tmp_29, || <Tracked>::default_constructed())
                        })
                    }
                } = RvalueRef(__tmp_28)
            )
        })
    };
    {
        temporary!(__tmp_31: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_31, Tracked::constructor_2(__tmp_31.as_pointer(), 2));
            assign!(
                *match (temporary!(__tmp_33 = Rc::new(RefCell::new(2))),) {
                    (__tmp_32,) => {
                        ({
                            (*maps.borrow_mut())[(1) as usize]
                                .subscript_move(__tmp_32, || <Tracked>::default_constructed())
                        })
                    }
                } = RvalueRef(__tmp_31)
            )
        })
    };
    Swappable::swap(
        (maps.decay().offset(0)).bind_lvalue(),
        (maps.decay().offset(1)).bind_lvalue(),
    );
    {
        temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*maps.borrow())[(0) as usize].len() == 1_usize)
                && (match (temporary!(__tmp_35 = Rc::new(RefCell::new(2))),) {
                    (__tmp_34,) => {
                        ({
                            (*maps.borrow_mut())[(0) as usize]
                                .subscript_move(__tmp_34, || <Tracked>::default_constructed())
                        })
                    }
                }
                .with(|__s| __s.v)
                    == 2)
        )
    };
    {
        temporary!(__tmp_37: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*maps.borrow())[(1) as usize].len() == 1_usize)
                && (match (temporary!(__tmp_37 = Rc::new(RefCell::new(1))),) {
                    (__tmp_36,) => {
                        ({
                            (*maps.borrow_mut())[(1) as usize]
                                .subscript_move(__tmp_36, || <Tracked>::default_constructed())
                        })
                    }
                }
                .with(|__s| __s.v)
                    == 1)
        )
    };
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(c1, CopyOnly::constructor_1(1));
    object!(c2, CopyOnly::constructor_1(2));
    Swappable::swap(
        (c1.as_pointer()).bind_lvalue(),
        (c2.as_pointer()).bind_lvalue(),
    );
    assert!(({ (*c1.borrow()).v } == 2) && ({ (*c2.borrow()).v } == 1));
    assert!(
        (copy_only_copies_1.with(|rc| *rc.borrow()) == 3)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 1)
    );
    object!(cp, CopyOnlyPair, |cp| {
        CopyOnly::constructor_1(field_ptr!(cp.clone(), x), 3);
        CopyOnly::constructor_1(field_ptr!(cp.clone(), y), 4);
    });
    Swappable::swap(
        (field_ptr!(cp.as_pointer(), x)).bind_lvalue(),
        (field_ptr!(cp.as_pointer(), y)).bind_lvalue(),
    );
    assert!(({ (*cp.borrow()).x.v } == 4) && ({ (*cp.borrow()).y.v } == 3));
    assert!(
        (copy_only_copies_1.with(|rc| *rc.borrow()) == 6)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 2)
    );
    let carr: Value<Box<[CopyOnly]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        CopyOnly::constructor_1(carr.as_pointer().decay().offset(0), 5);
        CopyOnly::constructor_1(carr.as_pointer().decay().offset(1), 6);
    };
    let _dtor_carr =
        std::mem::DropGuard::new(carr.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    Swappable::swap(
        (carr.decay().offset(0)).bind_lvalue(),
        (carr.decay().offset(1)).bind_lvalue(),
    );
    assert!(
        ({ (*carr.borrow())[(0) as usize].v } == 6) && ({ (*carr.borrow())[(1) as usize].v } == 5)
    );
    assert!(
        (copy_only_copies_1.with(|rc| *rc.borrow()) == 9)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 3)
    );
    object!(mv1, Moved::constructor_1(1));
    object!(mv2, Moved::constructor_1(2));
    Swappable::swap(
        (mv1.as_pointer()).bind_lvalue(),
        (mv2.as_pointer()).bind_lvalue(),
    );
    assert!(({ (*mv1.borrow()).v } == 2) && ({ (*mv2.borrow()).v } == 1));
    assert!(({ swapped_once_6() }));
    object!(mp, MovedPair, |mp| {
        Moved::constructor_1(field_ptr!(mp.clone(), x), 3);
        Moved::constructor_1(field_ptr!(mp.clone(), y), 4);
    });
    Swappable::swap(
        (field_ptr!(mp.as_pointer(), x)).bind_lvalue(),
        (field_ptr!(mp.as_pointer(), y)).bind_lvalue(),
    );
    assert!(({ (*mp.borrow()).x.v } == 4) && ({ (*mp.borrow()).y.v } == 3));
    assert!(({ swapped_once_6() }));
    let marr: Value<Box<[Moved]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        Moved::constructor_1(marr.as_pointer().decay().offset(0), 5);
        Moved::constructor_1(marr.as_pointer().decay().offset(1), 6);
    };
    let _dtor_marr =
        std::mem::DropGuard::new(marr.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    Swappable::swap(
        (marr.decay().offset(0)).bind_lvalue(),
        (marr.decay().offset(1)).bind_lvalue(),
    );
    assert!(
        ({ (*marr.borrow())[(0) as usize].v } == 6) && ({ (*marr.borrow())[(1) as usize].v } == 5)
    );
    assert!(({ swapped_once_6() }));
    Swappable::swap(
        (mv1.as_pointer()).bind_lvalue(),
        (mv1.as_pointer()).bind_lvalue(),
    );
    assert!(({ (*mv1.borrow()).v } == 2));
    assert!(({ swapped_once_6() }));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let o1: Value<Owner> = Rc::new(RefCell::new({
        temporary!(__tmp_38: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Owner {
            p: Some(Rc::new(RefCell::new(
                (temporary!(__tmp_38 = Rc::new(RefCell::new(1))).read()),
            ))),
        }
    }));
    let _dtor_o1 =
        std::mem::DropGuard::new(o1.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    let o2: Value<Owner> = Rc::new(RefCell::new({
        temporary!(__tmp_39: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Owner {
            p: Some(Rc::new(RefCell::new(
                (temporary!(__tmp_39 = Rc::new(RefCell::new(2))).read()),
            ))),
        }
    }));
    let _dtor_o2 =
        std::mem::DropGuard::new(o2.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    Swappable::swap(
        (o1.as_pointer()).bind_lvalue(),
        (o2.as_pointer()).bind_lvalue(),
    );
    assert!(
        (({ (*o1.borrow()).p.clone() }.as_pointer().read()) == 2)
            && (({ (*o2.borrow()).p.clone() }.as_pointer().read()) == 1)
    );
    return copies_0.with(|rc| *rc.borrow());
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = copy_only_copies_1.with(|_| ());
    let _ = copy_only_dtors_2.with(|_| ());
    let _ = moves_3.with(|_| ());
    let _ = move_assigns_4.with(|_| ());
    let _ = moved_dtors_5.with(|_| ());
}
