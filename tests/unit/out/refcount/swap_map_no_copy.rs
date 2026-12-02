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
#[derive(
    Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom, Destructible, Swappable,
)]
#[cpp_from(i32, construct_1, value)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
}
impl CopyConstructible for Tracked {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<Tracked>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl MoveConstructible for Tracked {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<Tracked>) {
        field!((*this), v).write(o.with(|__s| __s.v));
    }
}
impl CopyAssignable for Tracked {
    fn copy_assign(this: &Ptr<Self>, o: Ptr<Tracked>) -> Ptr<Tracked> {
        field!((*this), v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return (*this).clone();
    }
}
impl MoveAssignable for Tracked {
    fn move_assign(this: &Ptr<Self>, o: Ptr<Tracked>) -> Ptr<Tracked> {
        field!((*this), v).write(o.with(|__s| __s.v));
        return (*this).clone();
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        let __src: Value<Tracked> = Rc::new(RefCell::new(Tracked { v: self.v.clone() }));
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
impl DefaultConstructible for Tracked {
    fn default_constructor(this: &Ptr<Self>) {
        {
            TrackedImpl::construct_2(this);
        }
    }
}
impl Default for Tracked {
    fn default() -> Self {
        {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::construct_2(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    Swappable,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: Tracked,
    #[offset(4)]
    #[byte_size(4)]
    pub y: Tracked,
}
impl DefaultConstructible for Pair {
    fn default_constructor(this: &Ptr<Self>) {
        {
            PairImpl::construct_1(this);
        }
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    Swappable,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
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
impl DefaultConstructible for Arrays {
    fn default_constructor(this: &Ptr<Self>) {
        {
            ArraysImpl::construct_1(this);
        }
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
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    DefaultConstructible,
    Movable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct CopyOnly {
    #[offset(0)]
    pub v: i32,
}
impl CopyConstructible for CopyOnly {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<CopyOnly>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        (*copy_only_copies_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for CopyOnly {
    fn destroy(this: &Ptr<Self>) {
        (*copy_only_dtors_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for CopyOnly {
    fn copy_assign(this: &Ptr<Self>, o: Ptr<CopyOnly>) -> Ptr<CopyOnly> {
        field!((*this), v).write(o.with(|__s| __s.v));
        (*copy_only_copies_1.with(Value::clone).borrow_mut()).prefix_inc();
        return (*this).clone();
    }
}
impl Clone for CopyOnly {
    fn clone(&self) -> Self {
        let __src: Value<CopyOnly> = Rc::new(RefCell::new(CopyOnly { v: self.v.clone() }));
        let __v: Value<CopyOnly> = Rc::new(RefCell::new(<CopyOnly>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    DefaultConstructible,
    Memberwise,
    MoveConstructible,
    Swappable,
    Default,
)]
#[memberwise(copy_constructor, copy_assign, move_assign)]
#[byte_size(8)]
pub struct CopyOnlyPair {
    #[offset(0)]
    #[byte_size(4)]
    #[destroy]
    pub x: CopyOnly,
    #[offset(4)]
    #[byte_size(4)]
    #[destroy]
    pub y: CopyOnly,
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
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    DefaultConstructible,
    Swappable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct Moved {
    #[offset(0)]
    pub v: i32,
}
impl CopyConstructible for Moved {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<Moved>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl MoveConstructible for Moved {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<Moved>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*moves_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for Moved {
    fn copy_assign(this: &Ptr<Self>, o: Ptr<Moved>) -> Ptr<Moved> {
        field!((*this), v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return (*this).clone();
    }
}
impl MoveAssignable for Moved {
    fn move_assign(this: &Ptr<Self>, o: Ptr<Moved>) -> Ptr<Moved> {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*move_assigns_4.with(Value::clone).borrow_mut()).prefix_inc();
        return (*this).clone();
    }
}
impl Destructible for Moved {
    fn destroy(this: &Ptr<Self>) {
        (*moved_dtors_5.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Clone for Moved {
    fn clone(&self) -> Self {
        let __src: Value<Moved> = Rc::new(RefCell::new(Moved { v: self.v.clone() }));
        let __v: Value<Moved> = Rc::new(RefCell::new(<Moved>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    DefaultConstructible,
    Memberwise,
    Swappable,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[byte_size(8)]
pub struct MovedPair {
    #[offset(0)]
    #[byte_size(4)]
    #[destroy]
    pub x: Moved,
    #[offset(4)]
    #[byte_size(4)]
    #[destroy]
    pub y: Moved,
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
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Swappable, Default,
)]
#[memberwise(move_constructor, move_assign)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Option<Value<i32>>,
}
impl DefaultConstructible for Owner {
    fn default_constructor(this: &Ptr<Self>) {
        {
            OwnerImpl::construct_1(this);
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
    TrackedImpl::construct_1(&a.as_pointer(), { 1 });
    let b: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
    TrackedImpl::construct_1(&b.as_pointer(), { 2 });
    Swappable::swap(&a.as_pointer(), b.as_pointer());
    assert!(({ (*a.borrow()).v } == 2) && ({ (*b.borrow()).v } == 1));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let m1: Value<Map<i32, (Value<i32>, Value<Tracked>)>> = Rc::new(RefCell::new(Map::new()));
    ({
        let _o: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::construct_1(&_o.as_pointer(), { 10 });
        MoveAssignable::move_assign(
            &match (Rc::new(RefCell::new(1)).as_pointer(),) {
                (__tmp_0,) => {
                    ({
                        (*m1.borrow_mut()).subscript_move(
                            __tmp_0,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            },
            _o.as_pointer(),
        )
    });
    ({
        let _o: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::construct_1(&_o.as_pointer(), { 20 });
        MoveAssignable::move_assign(
            &match (Rc::new(RefCell::new(2)).as_pointer(),) {
                (__tmp_1,) => {
                    ({
                        (*m1.borrow_mut()).subscript_move(
                            __tmp_1,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            },
            _o.as_pointer(),
        )
    });
    let m2: Value<Map<i32, (Value<i32>, Value<Tracked>)>> = Rc::new(RefCell::new(Map::new()));
    ({
        let _o: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::construct_1(&_o.as_pointer(), { 30 });
        MoveAssignable::move_assign(
            &match (Rc::new(RefCell::new(3)).as_pointer(),) {
                (__tmp_2,) => {
                    ({
                        (*m2.borrow_mut()).subscript_move(
                            __tmp_2,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            },
            _o.as_pointer(),
        )
    });
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    Swappable::swap(
        &match (Rc::new(RefCell::new(1)).as_pointer(),) {
            (__tmp_3,) => {
                ({
                    (*m1.borrow_mut()).subscript_move(
                        __tmp_3,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default(),
                    )
                })
            }
        },
        match (Rc::new(RefCell::new(2)).as_pointer(),) {
            (__tmp_4,) => {
                ({
                    (*m1.borrow_mut()).subscript_move(
                        __tmp_4,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default(),
                    )
                })
            }
        },
    );
    assert!(
        (match (Rc::new(RefCell::new(1)).as_pointer(),) {
            (__tmp_5,) => {
                ({
                    (*m1.borrow_mut()).subscript_move(
                        __tmp_5,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default(),
                    )
                })
            }
        }
        .with(|__s| __s.v)
            == 20)
            && (match (Rc::new(RefCell::new(2)).as_pointer(),) {
                (__tmp_6,) => {
                    ({
                        (*m1.borrow_mut()).subscript_move(
                            __tmp_6,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            }
            .with(|__s| __s.v)
                == 10)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    Swappable::swap(&m1.as_pointer(), m2.as_pointer());
    assert!(
        ((*m1.borrow()).len() == 1_usize)
            && (match (Rc::new(RefCell::new(3)).as_pointer(),) {
                (__tmp_7,) => {
                    ({
                        (*m1.borrow_mut()).subscript_move(
                            __tmp_7,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            }
            .with(|__s| __s.v)
                == 30)
    );
    assert!(
        (((*m2.borrow()).len() == 2_usize)
            && (match (Rc::new(RefCell::new(1)).as_pointer(),) {
                (__tmp_8,) => {
                    ({
                        (*m2.borrow_mut()).subscript_move(
                            __tmp_8,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            }
            .with(|__s| __s.v)
                == 20))
            && (match (Rc::new(RefCell::new(2)).as_pointer(),) {
                (__tmp_9,) => {
                    ({
                        (*m2.borrow_mut()).subscript_move(
                            __tmp_9,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            }
            .with(|__s| __s.v)
                == 10)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let arr: Value<Box<[Tracked]>> = Rc::new(RefCell::new(Box::new([
        {
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct_1(&__v.as_pointer(), { 1 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        {
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct_1(&__v.as_pointer(), { 2 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        {
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct_1(&__v.as_pointer(), { 3 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    ])));
    Swappable::swap(&arr.decay().offset(0), arr.decay().offset(2));
    assert!(
        ({ (*arr.borrow())[(0) as usize].v } == 3) && ({ (*arr.borrow())[(2) as usize].v } == 1)
    );
    Swappable::swap(&arr.decay().offset(1), arr.decay().offset(1));
    assert!(({ (*arr.borrow())[(1) as usize].v } == 2));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let vec_: Value<Vec<Tracked>> = Rc::new(RefCell::new(Vec::new()));
    {
        let mut __tmp_10 = {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::construct_1(&__v.as_pointer(), { 4 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*vec_.borrow_mut()).push(__tmp_10);
    };
    {
        let mut __tmp_11 = {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::construct_1(&__v.as_pointer(), { 5 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*vec_.borrow_mut()).push(__tmp_11);
    };
    Swappable::swap(&vec_.decay().offset(0_usize), vec_.decay().offset(1_usize));
    assert!(({ (*vec_.borrow())[0_usize].v } == 5) && ({ (*vec_.borrow())[1_usize].v } == 4));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let pairs: Value<Box<[Pair]>> = Rc::new(RefCell::new(Box::new([
        Pair {
            x: {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::construct_1(&__v.as_pointer(), { 6 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            y: {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::construct_1(&__v.as_pointer(), { 7 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        },
        Pair {
            x: {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::construct_1(&__v.as_pointer(), { 8 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            y: {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::construct_1(&__v.as_pointer(), { 9 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        },
    ])));
    let p: Value<Pair> = Rc::new(RefCell::new(Pair {
        x: {
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct_1(&__v.as_pointer(), { 10 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        y: {
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct_1(&__v.as_pointer(), { 11 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    }));
    Swappable::swap(
        &field_ptr!(pairs.decay().offset(0), x),
        field_ptr!(p.as_pointer(), y),
    );
    assert!(({ (*pairs.borrow())[(0) as usize].x.v } == 11) && ({ (*p.borrow()).y.v } == 6));
    Swappable::swap(&pairs.decay().offset(0), pairs.decay().offset(1));
    assert!(
        ({ (*pairs.borrow())[(0) as usize].x.v } == 8)
            && ({ (*pairs.borrow())[(1) as usize].x.v } == 11)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    Swappable::swap(
        &field_ptr!(p.as_pointer(), x),
        field_ptr!(p.as_pointer(), y),
    );
    assert!(({ (*p.borrow()).x.v } == 6) && ({ (*p.borrow()).y.v } == 10));
    Swappable::swap(
        &field_ptr!(pairs.decay().offset(0), x),
        field_ptr!(pairs.decay().offset(1), y),
    );
    assert!(
        ({ (*pairs.borrow())[(0) as usize].x.v } == 7)
            && ({ (*pairs.borrow())[(1) as usize].y.v } == 8)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let arrays: Value<Arrays> = Rc::new(RefCell::new(<Arrays>::zero_init()));
    ArraysImpl::construct_1(&arrays.as_pointer());
    field!(array_elem!(arrays.as_pointer(), a, 0), v).write(1);
    field!(array_elem!(arrays.as_pointer(), b, 1), v).write(2);
    Swappable::swap(
        &array_field_ptr!(arrays.as_pointer(), a).offset((0) as isize),
        array_field_ptr!(arrays.as_pointer(), b).offset((1) as isize),
    );
    assert!(
        (array_elem!(arrays.as_pointer(), a, 0).with(|__s| __s.v) == 2)
            && (array_elem!(arrays.as_pointer(), b, 1).with(|__s| __s.v) == 1)
    );
    Swappable::swap(
        &array_field_ptr!(arrays.as_pointer(), a).offset((0) as isize),
        array_field_ptr!(arrays.as_pointer(), a).offset((1) as isize),
    );
    assert!(
        (array_elem!(arrays.as_pointer(), a, 0).with(|__s| __s.v) == 0)
            && (array_elem!(arrays.as_pointer(), a, 1).with(|__s| __s.v) == 2)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let grid: Value<Vec<Vec<Tracked>>> =
        Rc::new(RefCell::new(Vec::from_fn(2_usize, |_| Default::default())));
    match (grid.decay().offset(0_usize), {
        {
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct_1(&__v.as_pointer(), { 1 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    }) {
        (__tmp_12, mut __tmp_13) => {
            __tmp_12.with_mut(|__v: &mut Vec<Tracked>| __v.push(__tmp_13));
        }
    };
    match (grid.decay().offset(0_usize), {
        {
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct_1(&__v.as_pointer(), { 2 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    }) {
        (__tmp_14, mut __tmp_15) => {
            __tmp_14.with_mut(|__v: &mut Vec<Tracked>| __v.push(__tmp_15));
        }
    };
    match (grid.decay().offset(1_usize), {
        {
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct_1(&__v.as_pointer(), { 3 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    }) {
        (__tmp_16, mut __tmp_17) => {
            __tmp_16.with_mut(|__v: &mut Vec<Tracked>| __v.push(__tmp_17));
        }
    };
    Swappable::swap(
        &grid.decay().offset(0_usize).decay().offset(1_usize),
        grid.decay().offset(1_usize).decay().offset(0_usize),
    );
    assert!(
        (index!(elem!(grid.decay(), 0_usize), 1_usize).with(|__s| __s.v) == 3)
            && (index!(elem!(grid.decay(), 1_usize), 0_usize).with(|__s| __s.v) == 2)
    );
    Swappable::swap(&grid.decay().offset(0_usize), grid.decay().offset(1_usize));
    assert!(
        ({
            ((*grid.decay().offset(0_usize).upgrade().deref()).len() == 1_usize)
                && (index!(elem!(grid.decay(), 0_usize), 0_usize).with(|__s| __s.v) == 2)
        })
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let maps: Value<Box<[Map<i32, (Value<i32>, Value<Tracked>)>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| Map::new())
            .collect::<Box<[Map<i32, (Value<i32>, Value<Tracked>)>]>>(),
    ));
    ({
        let _o: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::construct_1(&_o.as_pointer(), { 1 });
        MoveAssignable::move_assign(
            &match (Rc::new(RefCell::new(1)).as_pointer(),) {
                (__tmp_18,) => {
                    ({
                        (*maps.borrow_mut())[(0) as usize].subscript_move(
                            __tmp_18,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            },
            _o.as_pointer(),
        )
    });
    ({
        let _o: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::construct_1(&_o.as_pointer(), { 2 });
        MoveAssignable::move_assign(
            &match (Rc::new(RefCell::new(2)).as_pointer(),) {
                (__tmp_19,) => {
                    ({
                        (*maps.borrow_mut())[(1) as usize].subscript_move(
                            __tmp_19,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            },
            _o.as_pointer(),
        )
    });
    Swappable::swap(&maps.decay().offset(0), maps.decay().offset(1));
    assert!(
        ((*maps.borrow())[(0) as usize].len() == 1_usize)
            && (match (Rc::new(RefCell::new(2)).as_pointer(),) {
                (__tmp_20,) => {
                    ({
                        (*maps.borrow_mut())[(0) as usize].subscript_move(
                            __tmp_20,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            }
            .with(|__s| __s.v)
                == 2)
    );
    assert!(
        ((*maps.borrow())[(1) as usize].len() == 1_usize)
            && (match (Rc::new(RefCell::new(1)).as_pointer(),) {
                (__tmp_21,) => {
                    ({
                        (*maps.borrow_mut())[(1) as usize].subscript_move(
                            __tmp_21,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            }
            .with(|__s| __s.v)
                == 1)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let c1: Value<CopyOnly> = Rc::new(RefCell::new(<CopyOnly>::zero_init()));
    CopyOnlyImpl::construct(&c1.as_pointer(), { 1 });
    let _dtor_c1 =
        std::mem::DropGuard::new(c1.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    let c2: Value<CopyOnly> = Rc::new(RefCell::new(<CopyOnly>::zero_init()));
    CopyOnlyImpl::construct(&c2.as_pointer(), { 2 });
    let _dtor_c2 =
        std::mem::DropGuard::new(c2.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    Swappable::swap(&c1.as_pointer(), c2.as_pointer());
    assert!(({ (*c1.borrow()).v } == 2) && ({ (*c2.borrow()).v } == 1));
    assert!(
        (copy_only_copies_1.with(|rc| *rc.borrow()) == 3)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 1)
    );
    let cp: Value<CopyOnlyPair> = Rc::new(RefCell::new(CopyOnlyPair {
        x: {
            let __v: Value<CopyOnly> = Rc::new(RefCell::new(<CopyOnly>::zero_init()));
            CopyOnlyImpl::construct(&__v.as_pointer(), { 3 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        y: {
            let __v: Value<CopyOnly> = Rc::new(RefCell::new(<CopyOnly>::zero_init()));
            CopyOnlyImpl::construct(&__v.as_pointer(), { 4 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    }));
    let _dtor_cp =
        std::mem::DropGuard::new(cp.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    Swappable::swap(
        &field_ptr!(cp.as_pointer(), x),
        field_ptr!(cp.as_pointer(), y),
    );
    assert!(({ (*cp.borrow()).x.v } == 4) && ({ (*cp.borrow()).y.v } == 3));
    assert!(
        (copy_only_copies_1.with(|rc| *rc.borrow()) == 6)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 2)
    );
    let carr: Value<Box<[CopyOnly]>> = Rc::new(RefCell::new(Box::new([
        {
            let __v: Value<CopyOnly> = Rc::new(RefCell::new(<CopyOnly>::zero_init()));
            CopyOnlyImpl::construct(&__v.as_pointer(), { 5 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        {
            let __v: Value<CopyOnly> = Rc::new(RefCell::new(<CopyOnly>::zero_init()));
            CopyOnlyImpl::construct(&__v.as_pointer(), { 6 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    ])));
    Swappable::swap(&carr.decay().offset(0), carr.decay().offset(1));
    assert!(
        ({ (*carr.borrow())[(0) as usize].v } == 6) && ({ (*carr.borrow())[(1) as usize].v } == 5)
    );
    assert!(
        (copy_only_copies_1.with(|rc| *rc.borrow()) == 9)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 3)
    );
    let mv1: Value<Moved> = Rc::new(RefCell::new(<Moved>::zero_init()));
    MovedImpl::construct(&mv1.as_pointer(), { 1 });
    let _dtor_mv1 =
        std::mem::DropGuard::new(mv1.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    let mv2: Value<Moved> = Rc::new(RefCell::new(<Moved>::zero_init()));
    MovedImpl::construct(&mv2.as_pointer(), { 2 });
    let _dtor_mv2 =
        std::mem::DropGuard::new(mv2.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    Swappable::swap(&mv1.as_pointer(), mv2.as_pointer());
    assert!(({ (*mv1.borrow()).v } == 2) && ({ (*mv2.borrow()).v } == 1));
    assert!(({ swapped_once_6() }));
    let mp: Value<MovedPair> = Rc::new(RefCell::new(MovedPair {
        x: {
            let __v: Value<Moved> = Rc::new(RefCell::new(<Moved>::zero_init()));
            MovedImpl::construct(&__v.as_pointer(), { 3 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        y: {
            let __v: Value<Moved> = Rc::new(RefCell::new(<Moved>::zero_init()));
            MovedImpl::construct(&__v.as_pointer(), { 4 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    }));
    let _dtor_mp =
        std::mem::DropGuard::new(mp.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    Swappable::swap(
        &field_ptr!(mp.as_pointer(), x),
        field_ptr!(mp.as_pointer(), y),
    );
    assert!(({ (*mp.borrow()).x.v } == 4) && ({ (*mp.borrow()).y.v } == 3));
    assert!(({ swapped_once_6() }));
    let marr: Value<Box<[Moved]>> = Rc::new(RefCell::new(Box::new([
        {
            let __v: Value<Moved> = Rc::new(RefCell::new(<Moved>::zero_init()));
            MovedImpl::construct(&__v.as_pointer(), { 5 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        {
            let __v: Value<Moved> = Rc::new(RefCell::new(<Moved>::zero_init()));
            MovedImpl::construct(&__v.as_pointer(), { 6 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    ])));
    Swappable::swap(&marr.decay().offset(0), marr.decay().offset(1));
    assert!(
        ({ (*marr.borrow())[(0) as usize].v } == 6) && ({ (*marr.borrow())[(1) as usize].v } == 5)
    );
    assert!(({ swapped_once_6() }));
    Swappable::swap(&mv1.as_pointer(), mv1.as_pointer());
    assert!(({ (*mv1.borrow()).v } == 2));
    assert!(({ swapped_once_6() }));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let o1: Value<Owner> = Rc::new(RefCell::new(Owner {
        p: Some(Rc::new(RefCell::new(1))),
    }));
    let o2: Value<Owner> = Rc::new(RefCell::new(Owner {
        p: Some(Rc::new(RefCell::new(2))),
    }));
    Swappable::swap(&o1.as_pointer(), o2.as_pointer());
    assert!(
        (({ (*o1.borrow()).p.clone() }.as_pointer().read()) == 2)
            && (({ (*o2.borrow()).p.clone() }.as_pointer().read()) == 1)
    );
    return copies_0.with(|rc| *rc.borrow());
}
pub trait ArraysImpl {
    fn construct_1(&self);
}
impl ArraysImpl for Ptr<Arrays> {
    fn construct_1(&self) {
        field!((*self), a).write(Box::new(std::array::from_fn::<_, 2, _>(|_| {
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct_2(&__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })));
        field!((*self), b).write(Box::new(std::array::from_fn::<_, 2, _>(|_| {
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct_2(&__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })));
    }
}
pub trait CopyOnlyImpl {
    fn construct(&self, v: i32);
}
impl CopyOnlyImpl for Ptr<CopyOnly> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
    }
}
pub trait MovedImpl {
    fn construct(&self, v: i32);
}
impl MovedImpl for Ptr<Moved> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
    }
}
pub trait OwnerImpl {
    fn construct_1(&self);
}
impl OwnerImpl for Ptr<Owner> {
    fn construct_1(&self) {
        field!((*self), p).write(None);
    }
}
pub trait PairImpl {
    fn construct_1(&self);
}
impl PairImpl for Ptr<Pair> {
    fn construct_1(&self) {
        TrackedImpl::construct_2(&field_ptr!(self, x));
        TrackedImpl::construct_2(&field_ptr!(self, y));
    }
}
pub trait TrackedImpl {
    fn construct_2(&self);
    fn construct_1(&self, v: i32);
}
impl TrackedImpl for Ptr<Tracked> {
    fn construct_2(&self) {
        field!((*self), v).write(0);
    }
    fn construct_1(&self, mut v: i32) {
        field!((*self), v).write(v);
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
