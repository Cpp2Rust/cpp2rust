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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Tracked>>) -> LvalueRef<Tracked> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for Tracked {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Tracked>) -> LvalueRef<Tracked> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        return LvalueRef::bind((this).clone());
    }
}
impl Default for Tracked {
    fn default() -> Self {
        { Tracked { v: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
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
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Pair>>) {
        let _a0 = _a0.as_pointer();
        Tracked::constructor_3(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        Tracked::constructor_3(field_ptr!(this, y), LvalueRef::bind(field_ptr!(_a0, y)));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Pair>) {
        let _a0 = _a0.as_pointer();
        Tracked::constructor_4(field_ptr!(this, x), RvalueRef::bind(field_ptr!(_a0, x)));
        Tracked::constructor_4(field_ptr!(this, y), RvalueRef::bind(field_ptr!(_a0, y)));
    }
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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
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
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Arrays>>) {
        let _a0 = _a0.as_pointer();
        for __tmp_0 in 0..2 {
            Tracked::constructor_3(
                field_ptr!(this, a).decay().offset(__tmp_0),
                LvalueRef::bind(array_field_ptr!(_a0, a).offset(__tmp_0)),
            );
        }
        for __tmp_1 in 0..2 {
            Tracked::constructor_3(
                field_ptr!(this, b).decay().offset(__tmp_1),
                LvalueRef::bind(array_field_ptr!(_a0, b).offset(__tmp_1)),
            );
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Arrays>) {
        let _a0 = _a0.as_pointer();
        for __tmp_2 in 0..2 {
            Tracked::constructor_4(
                field_ptr!(this, a).decay().offset(__tmp_2),
                RvalueRef::bind(array_field_ptr!(_a0, a).offset(__tmp_2)),
            );
        }
        for __tmp_3 in 0..2 {
            Tracked::constructor_4(
                field_ptr!(this, b).decay().offset(__tmp_3),
                RvalueRef::bind(array_field_ptr!(_a0, b).offset(__tmp_3)),
            );
        }
    }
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
    pub static copy_only_copies_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copy_only_dtors_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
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
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*copy_only_dtors_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for CopyOnly {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<CopyOnly>>) -> LvalueRef<CopyOnly> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copy_only_copies_1.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct CopyOnlyPair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: CopyOnly,
    #[offset(4)]
    #[byte_size(4)]
    pub y: CopyOnly,
}
impl CopyOnlyPair {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<CopyOnlyPair>>) {
        let _a0 = _a0.as_pointer();
        CopyOnly::constructor_2(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        CopyOnly::constructor_2(field_ptr!(this, y), LvalueRef::bind(field_ptr!(_a0, y)));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<CopyOnlyPair>) {
        let _a0 = _a0.as_pointer();
        CopyOnly::constructor_2(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        CopyOnly::constructor_2(field_ptr!(this, y), LvalueRef::bind(field_ptr!(_a0, y)));
    }
}
thread_local!(
    pub static moves_3: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static move_assigns_4: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moved_dtors_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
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
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Moved>>) -> LvalueRef<Moved> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for Moved {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Moved>) -> LvalueRef<Moved> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*move_assigns_4.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for Moved {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*moved_dtors_5.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct MovedPair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: Moved,
    #[offset(4)]
    #[byte_size(4)]
    pub y: Moved,
}
impl MovedPair {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<MovedPair>>) {
        let _a0 = _a0.as_pointer();
        Moved::constructor_2(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        Moved::constructor_2(field_ptr!(this, y), LvalueRef::bind(field_ptr!(_a0, y)));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<MovedPair>) {
        let _a0 = _a0.as_pointer();
        Moved::constructor_3(field_ptr!(this, x), RvalueRef::bind(field_ptr!(_a0, x)));
        Moved::constructor_3(field_ptr!(this, y), RvalueRef::bind(field_ptr!(_a0, y)));
    }
}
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Option<Value<i32>>,
}
impl Owner {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Owner>) {
        let _a0 = _a0.as_pointer();
        field!(this, p).write(field!(_a0, p).with_mut(|__v: &mut Option<Value<i32>>| __v.take()));
    }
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
    swap(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue(),
    );
    assert!((({ (*a.borrow()).v } == 2) && ({ (*b.borrow()).v } == 1)));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let m1: Value<Map<i32, (Value<i32>, Value<Tracked>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m1 = std::mem::DropGuard::new(m1.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        temporary!(__tmp_4: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_4, Tracked::constructor_2(__tmp_4.as_pointer(), 10));
            assign!(
                *(match (temporary!(__tmp_6 = Rc::new(RefCell::new(1))),) {
                    (__tmp_5,) => {
                        ({
                            (*m1.borrow_mut())
                                .subscript_move((__tmp_5), || <Tracked>::default_constructed())
                        })
                    }
                })
                .as_pointer() = RvalueRef(__tmp_4)
            )
        })
    };
    {
        temporary!(__tmp_7: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_7, Tracked::constructor_2(__tmp_7.as_pointer(), 20));
            assign!(
                *(match (temporary!(__tmp_9 = Rc::new(RefCell::new(2))),) {
                    (__tmp_8,) => {
                        ({
                            (*m1.borrow_mut())
                                .subscript_move((__tmp_8), || <Tracked>::default_constructed())
                        })
                    }
                })
                .as_pointer() = RvalueRef(__tmp_7)
            )
        })
    };
    let m2: Value<Map<i32, (Value<i32>, Value<Tracked>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m2 = std::mem::DropGuard::new(m2.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        temporary!(__tmp_10: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_10, Tracked::constructor_2(__tmp_10.as_pointer(), 30));
            assign!(
                *(match (temporary!(__tmp_12 = Rc::new(RefCell::new(3))),) {
                    (__tmp_11,) => {
                        ({
                            (*m2.borrow_mut())
                                .subscript_move((__tmp_11), || <Tracked>::default_constructed())
                        })
                    }
                })
                .as_pointer() = RvalueRef(__tmp_10)
            )
        })
    };
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    swap(
        ((match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_13,) => {
                ({
                    (*m1.borrow_mut())
                        .subscript_move((__tmp_13), || <Tracked>::default_constructed())
                })
            }
        })
        .as_pointer())
        .bind_lvalue(),
        ((match ((Rc::new(RefCell::new(2))).as_pointer(),) {
            (__tmp_14,) => {
                ({
                    (*m1.borrow_mut())
                        .subscript_move((__tmp_14), || <Tracked>::default_constructed())
                })
            }
        })
        .as_pointer())
        .bind_lvalue(),
    );
    assert!(
        (((match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_15,) => {
                ({
                    (*m1.borrow_mut())
                        .subscript_move((__tmp_15), || <Tracked>::default_constructed())
                })
            }
        })
        .as_pointer()
        .with(|__s| __s.v)
            == 20)
            && ((match ((Rc::new(RefCell::new(2))).as_pointer(),) {
                (__tmp_16,) => {
                    ({
                        (*m1.borrow_mut())
                            .subscript_move((__tmp_16), || <Tracked>::default_constructed())
                    })
                }
            })
            .as_pointer()
            .with(|__s| __s.v)
                == 10))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    swap(
        (m1.as_pointer()).bind_lvalue(),
        (m2.as_pointer()).bind_lvalue(),
    );
    assert!(
        (((*m1.borrow()).len() == 1_usize)
            && ((match ((Rc::new(RefCell::new(3))).as_pointer(),) {
                (__tmp_17,) => {
                    ({
                        (*m1.borrow_mut())
                            .subscript_move((__tmp_17), || <Tracked>::default_constructed())
                    })
                }
            })
            .as_pointer()
            .with(|__s| __s.v)
                == 30))
    );
    assert!(
        ((((*m2.borrow()).len() == 2_usize)
            && ((match ((Rc::new(RefCell::new(1))).as_pointer(),) {
                (__tmp_18,) => {
                    ({
                        (*m2.borrow_mut())
                            .subscript_move((__tmp_18), || <Tracked>::default_constructed())
                    })
                }
            })
            .as_pointer()
            .with(|__s| __s.v)
                == 20))
            && ((match ((Rc::new(RefCell::new(2))).as_pointer(),) {
                (__tmp_19,) => {
                    ({
                        (*m2.borrow_mut())
                            .subscript_move((__tmp_19), || <Tracked>::default_constructed())
                    })
                }
            })
            .as_pointer()
            .with(|__s| __s.v)
                == 10))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let arr: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        Tracked::constructor_2(arr.as_pointer().decay().offset(0), 1);
        Tracked::constructor_2(arr.as_pointer().decay().offset(1), 2);
        Tracked::constructor_2(arr.as_pointer().decay().offset(2), 3);
    };
    swap(
        (arr.decay().offset(0)).bind_lvalue(),
        (arr.decay().offset(2)).bind_lvalue(),
    );
    assert!(
        (({ (*arr.borrow())[(0) as usize].v } == 3) && ({ (*arr.borrow())[(2) as usize].v } == 1))
    );
    swap(
        (arr.decay().offset(1)).bind_lvalue(),
        (arr.decay().offset(1)).bind_lvalue(),
    );
    assert!(({ (*arr.borrow())[(1) as usize].v } == 2));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(vec_, (CxxVector<Tracked>), |vec_| Constructor::construct(
        (vec_.clone()),
        ()
    ));
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 4);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (vec_.as_pointer()).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 5);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (vec_.as_pointer()).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    swap(
        ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue(),
        ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue(),
    );
    assert!(
        (((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 5)
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 4))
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
    object!(p, (Pair), |p| {
        Tracked::constructor_2(field_ptr!(p.clone(), x), 10);
        Tracked::constructor_2(field_ptr!(p.clone(), y), 11);
    });
    swap(
        (field_ptr!(pairs.decay().offset(0), x)).bind_lvalue(),
        (field_ptr!(p.as_pointer(), y)).bind_lvalue(),
    );
    assert!((({ (*pairs.borrow())[(0) as usize].x.v } == 11) && ({ (*p.borrow()).y.v } == 6)));
    swap(
        (pairs.decay().offset(0)).bind_lvalue(),
        (pairs.decay().offset(1)).bind_lvalue(),
    );
    assert!(
        (({ (*pairs.borrow())[(0) as usize].x.v } == 8)
            && ({ (*pairs.borrow())[(1) as usize].x.v } == 11))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    swap(
        (field_ptr!(p.as_pointer(), x)).bind_lvalue(),
        (field_ptr!(p.as_pointer(), y)).bind_lvalue(),
    );
    assert!((({ (*p.borrow()).x.v } == 6) && ({ (*p.borrow()).y.v } == 10)));
    swap(
        (field_ptr!(pairs.decay().offset(0), x)).bind_lvalue(),
        (field_ptr!(pairs.decay().offset(1), y)).bind_lvalue(),
    );
    assert!(
        (({ (*pairs.borrow())[(0) as usize].x.v } == 7)
            && ({ (*pairs.borrow())[(1) as usize].y.v } == 8))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let arrays: Value<Arrays> = Rc::new(RefCell::new(<Arrays>::default()));
    field!(array_elem!(arrays.as_pointer(), a, 0), v).write(1);
    field!(array_elem!(arrays.as_pointer(), b, 1), v).write(2);
    swap(
        (array_field_ptr!(arrays.as_pointer(), a).offset((0) as isize)).bind_lvalue(),
        (array_field_ptr!(arrays.as_pointer(), b).offset((1) as isize)).bind_lvalue(),
    );
    assert!(
        ((array_elem!(arrays.as_pointer(), a, 0).with(|__s| __s.v) == 2)
            && (array_elem!(arrays.as_pointer(), b, 1).with(|__s| __s.v) == 1))
    );
    swap(
        (array_field_ptr!(arrays.as_pointer(), a).offset((0) as isize)).bind_lvalue(),
        (array_field_ptr!(arrays.as_pointer(), a).offset((1) as isize)).bind_lvalue(),
    );
    assert!(
        ((array_elem!(arrays.as_pointer(), a, 0).with(|__s| __s.v) == 0)
            && (array_elem!(arrays.as_pointer(), a, 1).with(|__s| __s.v) == 2))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(grid, (CxxVector<CxxVector<Tracked>>), |grid| {
        Constructor::construct((grid.clone()), ((2_usize),))
    });
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
                .bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    swap(
        ((CxxVector::element(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue(),
            (1_usize),
        ))
        .as_pointer())
        .bind_lvalue(),
        ((CxxVector::element(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
                .bind_lvalue(),
            (0_usize),
        ))
        .as_pointer())
        .bind_lvalue(),
    );
    assert!(
        (((CxxVector::element(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue(),
            (1_usize)
        ))
        .as_pointer()
        .with(|__s| __s.v)
            == 3)
            && ((CxxVector::element(
                ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
                    .bind_lvalue(),
                (0_usize)
            ))
            .as_pointer()
            .with(|__s| __s.v)
                == 2))
    );
    swap(
        ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue(),
        ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue(),
    );
    assert!(
        ((CxxVector::size(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue_const()
        ) == 1_usize)
            && ((CxxVector::element(
                ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                    .bind_lvalue(),
                (0_usize)
            ))
            .as_pointer()
            .with(|__s| __s.v)
                == 2))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let maps: Value<Box<[Map<i32, (Value<i32>, Value<Tracked>)>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| Map::new())
            .collect::<Box<[Map<i32, (Value<i32>, Value<Tracked>)>]>>(),
    ));
    let _dtor_maps = std::mem::DropGuard::new(maps.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        temporary!(__tmp_20: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_20, Tracked::constructor_2(__tmp_20.as_pointer(), 1));
            assign!(
                *(match (temporary!(__tmp_22 = Rc::new(RefCell::new(1))),) {
                    (__tmp_21,) => {
                        ({
                            ((*maps.borrow_mut())[(0) as usize])
                                .subscript_move((__tmp_21), || <Tracked>::default_constructed())
                        })
                    }
                })
                .as_pointer() = RvalueRef(__tmp_20)
            )
        })
    };
    {
        temporary!(__tmp_23: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_23, Tracked::constructor_2(__tmp_23.as_pointer(), 2));
            assign!(
                *(match (temporary!(__tmp_25 = Rc::new(RefCell::new(2))),) {
                    (__tmp_24,) => {
                        ({
                            ((*maps.borrow_mut())[(1) as usize])
                                .subscript_move((__tmp_24), || <Tracked>::default_constructed())
                        })
                    }
                })
                .as_pointer() = RvalueRef(__tmp_23)
            )
        })
    };
    swap(
        (maps.decay().offset(0)).bind_lvalue(),
        (maps.decay().offset(1)).bind_lvalue(),
    );
    assert!(
        ((((*maps.borrow())[(0) as usize]).len() == 1_usize)
            && ((match ((Rc::new(RefCell::new(2))).as_pointer(),) {
                (__tmp_26,) => {
                    ({
                        ((*maps.borrow_mut())[(0) as usize])
                            .subscript_move((__tmp_26), || <Tracked>::default_constructed())
                    })
                }
            })
            .as_pointer()
            .with(|__s| __s.v)
                == 2))
    );
    assert!(
        ((((*maps.borrow())[(1) as usize]).len() == 1_usize)
            && ((match ((Rc::new(RefCell::new(1))).as_pointer(),) {
                (__tmp_27,) => {
                    ({
                        ((*maps.borrow_mut())[(1) as usize])
                            .subscript_move((__tmp_27), || <Tracked>::default_constructed())
                    })
                }
            })
            .as_pointer()
            .with(|__s| __s.v)
                == 1))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(c1, CopyOnly::constructor_1(1));
    object!(c2, CopyOnly::constructor_1(2));
    swap(
        (c1.as_pointer()).bind_lvalue(),
        (c2.as_pointer()).bind_lvalue(),
    );
    assert!((({ (*c1.borrow()).v } == 2) && ({ (*c2.borrow()).v } == 1)));
    assert!(
        ((copy_only_copies_1.with(|rc| *rc.borrow()) == 3)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 1))
    );
    object!(cp, (CopyOnlyPair), |cp| {
        CopyOnly::constructor_1(field_ptr!(cp.clone(), x), 3);
        CopyOnly::constructor_1(field_ptr!(cp.clone(), y), 4);
    });
    swap(
        (field_ptr!(cp.as_pointer(), x)).bind_lvalue(),
        (field_ptr!(cp.as_pointer(), y)).bind_lvalue(),
    );
    assert!((({ (*cp.borrow()).x.v } == 4) && ({ (*cp.borrow()).y.v } == 3)));
    assert!(
        ((copy_only_copies_1.with(|rc| *rc.borrow()) == 6)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 2))
    );
    let carr: Value<Box<[CopyOnly]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        CopyOnly::constructor_1(carr.as_pointer().decay().offset(0), 5);
        CopyOnly::constructor_1(carr.as_pointer().decay().offset(1), 6);
    };
    let _dtor_carr = std::mem::DropGuard::new(carr.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    swap(
        (carr.decay().offset(0)).bind_lvalue(),
        (carr.decay().offset(1)).bind_lvalue(),
    );
    assert!(
        (({ (*carr.borrow())[(0) as usize].v } == 6)
            && ({ (*carr.borrow())[(1) as usize].v } == 5))
    );
    assert!(
        ((copy_only_copies_1.with(|rc| *rc.borrow()) == 9)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 3))
    );
    object!(mv1, Moved::constructor_1(1));
    object!(mv2, Moved::constructor_1(2));
    swap(
        (mv1.as_pointer()).bind_lvalue(),
        (mv2.as_pointer()).bind_lvalue(),
    );
    assert!((({ (*mv1.borrow()).v } == 2) && ({ (*mv2.borrow()).v } == 1)));
    assert!(({ swapped_once_6() }));
    object!(mp, (MovedPair), |mp| {
        Moved::constructor_1(field_ptr!(mp.clone(), x), 3);
        Moved::constructor_1(field_ptr!(mp.clone(), y), 4);
    });
    swap(
        (field_ptr!(mp.as_pointer(), x)).bind_lvalue(),
        (field_ptr!(mp.as_pointer(), y)).bind_lvalue(),
    );
    assert!((({ (*mp.borrow()).x.v } == 4) && ({ (*mp.borrow()).y.v } == 3)));
    assert!(({ swapped_once_6() }));
    let marr: Value<Box<[Moved]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        Moved::constructor_1(marr.as_pointer().decay().offset(0), 5);
        Moved::constructor_1(marr.as_pointer().decay().offset(1), 6);
    };
    let _dtor_marr = std::mem::DropGuard::new(marr.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    swap(
        (marr.decay().offset(0)).bind_lvalue(),
        (marr.decay().offset(1)).bind_lvalue(),
    );
    assert!(
        (({ (*marr.borrow())[(0) as usize].v } == 6)
            && ({ (*marr.borrow())[(1) as usize].v } == 5))
    );
    assert!(({ swapped_once_6() }));
    swap(
        (mv1.as_pointer()).bind_lvalue(),
        (mv1.as_pointer()).bind_lvalue(),
    );
    assert!(({ (*mv1.borrow()).v } == 2));
    assert!(({ swapped_once_6() }));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let o1: Value<Owner> = Rc::new(RefCell::new(Owner {
        p: Some(Rc::new(RefCell::new(1))),
    }));
    let _dtor_o1 = std::mem::DropGuard::new(o1.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let o2: Value<Owner> = Rc::new(RefCell::new(Owner {
        p: Some(Rc::new(RefCell::new(2))),
    }));
    let _dtor_o2 = std::mem::DropGuard::new(o2.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    swap(
        (o1.as_pointer()).bind_lvalue(),
        (o2.as_pointer()).bind_lvalue(),
    );
    assert!(
        (((({ (*o1.borrow()).p.clone() })
            .as_pointer()
            .bind_lvalue()
            .read())
            == 2)
            && ((({ (*o2.borrow()).p.clone() })
                .as_pointer()
                .bind_lvalue()
                .read())
                == 1))
    );
    return copies_0.with(|rc| *rc.borrow());
}
impl Constructor<()> for Tracked {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Tracked {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Tracked::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Pair::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for CopyOnly {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        CopyOnly::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Moved {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Moved::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Owner {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Owner::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = copy_only_copies_1.with(|_| ());
    let _ = copy_only_dtors_2.with(|_| ());
    let _ = moves_3.with(|_| ());
    let _ = move_assigns_4.with(|_| ());
    let _ = moved_dtors_5.with(|_| ());
}
