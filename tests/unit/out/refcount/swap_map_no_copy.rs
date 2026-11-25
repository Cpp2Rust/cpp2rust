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
#[derive(Record, ByteRepr, VaArg, FnPtrArg, MoveCtor, CppFrom, CopyAssign, MoveAssign)]
#[cpp_from(i32, new_1, value)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
}
impl Tracked {
    pub fn new_2() -> Self {
        Self { v: 0 }
    }
    pub fn new_1(mut v: i32) -> Self {
        Self { v: v }
    }
    pub fn copy_from(o: Ptr<Tracked>) -> Self {
        let __this: Tracked = Self {
            v: o.with(|__s| __s.v),
        };
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        __this
    }
    pub fn move_from(o: Ptr<Tracked>) -> Self {
        Self {
            v: o.with(|__s| __s.v),
        }
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        let __src: Value<Tracked> = Rc::new(RefCell::new(Tracked { v: self.v.clone() }));
        Tracked::copy_from(__src.as_pointer())
    }
}
impl Default for Tracked {
    fn default() -> Self {
        { Tracked::new_2() }
    }
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, MoveCtor, CopyAssign, MoveAssign, Default)]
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
    pub fn move_from(_a0: Ptr<Pair>) -> Self {
        Self {
            x: Tracked::move_from({ field_ptr!(_a0, x) }),
            y: Tracked::move_from({ field_ptr!(_a0, y) }),
        }
    }
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, MoveCtor, CopyAssign, MoveAssign)]
#[byte_size(16)]
pub struct Arrays {
    #[offset(0)]
    #[byte_size(8)]
    pub a: Box<[Tracked]>,
    #[offset(8)]
    #[byte_size(8)]
    pub b: Box<[Tracked]>,
}
impl Arrays {
    pub fn move_from(_a0: Ptr<Arrays>) -> Self {
        Self {
            a: Box::new(std::array::from_fn::<_, 2, _>(|__i: usize| {
                Tracked::move_from({ array_field_ptr!(_a0, a).offset(__i) })
            })),
            b: Box::new(std::array::from_fn::<_, 2, _>(|__i: usize| {
                Tracked::move_from({ array_field_ptr!(_a0, b).offset(__i) })
            })),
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
#[derive(Record, ByteRepr, VaArg, FnPtrArg, CppFrom, CopyAssign, Destructor, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct CopyOnly {
    #[offset(0)]
    pub v: i32,
}
impl CopyOnly {
    pub fn new(mut v: i32) -> Self {
        Self { v: v }
    }
    pub fn copy_from(o: Ptr<CopyOnly>) -> Self {
        let __this: CopyOnly = Self {
            v: o.with(|__s| __s.v),
        };
        (*copy_only_copies_1.with(Value::clone).borrow_mut()).prefix_inc();
        __this
    }
}
impl Clone for CopyOnly {
    fn clone(&self) -> Self {
        let __src: Value<CopyOnly> = Rc::new(RefCell::new(CopyOnly { v: self.v.clone() }));
        CopyOnly::copy_from(__src.as_pointer())
    }
}
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, CopyAssign, Destructor, Default)]
#[byte_size(8)]
pub struct CopyOnlyPair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: CopyOnly,
    #[offset(4)]
    #[byte_size(4)]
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
    VaArg,
    FnPtrArg,
    MoveCtor,
    CppFrom,
    CopyAssign,
    MoveAssign,
    Destructor,
    Default,
)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct Moved {
    #[offset(0)]
    pub v: i32,
}
impl Moved {
    pub fn new(mut v: i32) -> Self {
        Self { v: v }
    }
    pub fn copy_from(o: Ptr<Moved>) -> Self {
        let __this: Moved = Self {
            v: o.with(|__s| __s.v),
        };
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        __this
    }
    pub fn move_from(o: Ptr<Moved>) -> Self {
        let __this: Moved = Self {
            v: o.with(|__s| __s.v),
        };
        field!(o, v).write(-1_i32);
        (*moves_3.with(Value::clone).borrow_mut()).prefix_inc();
        __this
    }
}
impl Clone for Moved {
    fn clone(&self) -> Self {
        let __src: Value<Moved> = Rc::new(RefCell::new(Moved { v: self.v.clone() }));
        Moved::copy_from(__src.as_pointer())
    }
}
#[derive(
    Clone, Record, ByteRepr, VaArg, FnPtrArg, MoveCtor, CopyAssign, MoveAssign, Destructor, Default,
)]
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
    pub fn move_from(_a0: Ptr<MovedPair>) -> Self {
        Self {
            x: Moved::move_from({ field_ptr!(_a0, x) }),
            y: Moved::move_from({ field_ptr!(_a0, y) }),
        }
    }
}
pub fn swapped_once_6() -> bool {
    let mut ok: bool = ((moves_3.with(|rc| *rc.borrow()) == 1)
        && (move_assigns_4.with(|rc| *rc.borrow()) == 2))
        && (moved_dtors_5.with(|rc| *rc.borrow()) == 1);
    moves_3.with(|rc| {
        *rc.borrow_mut() = {
            match (
                {
                    {
                        match ({ 0 }, &mut (*moved_dtors_5.with(Value::clone).borrow_mut())) {
                            (__tmp_2, __tmp_3) => {
                                (*__tmp_3) = __tmp_2;
                                (*__tmp_3).clone()
                            }
                        }
                    }
                },
                &mut (*move_assigns_4.with(Value::clone).borrow_mut()),
            ) {
                (__tmp_0, __tmp_1) => {
                    (*__tmp_1) = __tmp_0;
                    (*__tmp_1).clone()
                }
            }
        }
    });
    return ok;
}
#[derive(Record, ByteRepr, FnPtrArg, MoveCtor, MoveAssign, Default)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Option<Value<i32>>,
}
impl Owner {
    pub fn move_from(_a0: Ptr<Owner>) -> Self {
        Self {
            p: field!(_a0, p).with_mut(|__v: &mut Option<Value<i32>>| __v.take()),
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Tracked> = Rc::new(RefCell::new(Tracked::new_1({ 1 })));
    let b: Value<Tracked> = Rc::new(RefCell::new(Tracked::new_1({ 2 })));
    cpp_swap!(a.as_pointer(), b.as_pointer());
    assert!(({ ({ (*a.borrow()).v } == 2) && ({ (*b.borrow()).v } == 1) }));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let m1: Value<Map<i32, (Value<i32>, Value<Tracked>)>> = Rc::new(RefCell::new(Map::new()));
    ({
        let _o: Value<Tracked> = Rc::new(RefCell::new(Tracked::new_1({ 10 })));
        TrackedImpl::move_assign(
            &match (Rc::new(RefCell::new(1)).as_pointer(),) {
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
            _o.as_pointer(),
        )
    });
    ({
        let _o: Value<Tracked> = Rc::new(RefCell::new(Tracked::new_1({ 20 })));
        TrackedImpl::move_assign(
            &match (Rc::new(RefCell::new(2)).as_pointer(),) {
                (__tmp_5,) => {
                    ({
                        (*m1.borrow_mut()).subscript_move(
                            __tmp_5,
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
        let _o: Value<Tracked> = Rc::new(RefCell::new(Tracked::new_1({ 30 })));
        TrackedImpl::move_assign(
            &match (Rc::new(RefCell::new(3)).as_pointer(),) {
                (__tmp_6,) => {
                    ({
                        (*m2.borrow_mut()).subscript_move(
                            __tmp_6,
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
    cpp_swap!(
        match (Rc::new(RefCell::new(1)).as_pointer(),) {
            (__tmp_7,) => {
                ({
                    (*m1.borrow_mut()).subscript_move(
                        __tmp_7,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default(),
                    )
                })
            }
        },
        match (Rc::new(RefCell::new(2)).as_pointer(),) {
            (__tmp_8,) => {
                ({
                    (*m1.borrow_mut()).subscript_move(
                        __tmp_8,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default(),
                    )
                })
            }
        }
    );
    assert!(
        (match (Rc::new(RefCell::new(1)).as_pointer(),) {
            (__tmp_9,) => {
                ({
                    (*m1.borrow_mut()).subscript_move(
                        __tmp_9,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default(),
                    )
                })
            }
        }
        .with(|__s| __s.v)
            == 20)
            && (match (Rc::new(RefCell::new(2)).as_pointer(),) {
                (__tmp_10,) => {
                    ({
                        (*m1.borrow_mut()).subscript_move(
                            __tmp_10,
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
    cpp_swap!(m1.as_pointer(), m2.as_pointer());
    assert!(
        ((*m1.borrow()).len() == 1_usize)
            && (match (Rc::new(RefCell::new(3)).as_pointer(),) {
                (__tmp_11,) => {
                    ({
                        (*m1.borrow_mut()).subscript_move(
                            __tmp_11,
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
                (__tmp_12,) => {
                    ({
                        (*m2.borrow_mut()).subscript_move(
                            __tmp_12,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            }
            .with(|__s| __s.v)
                == 20))
            && (match (Rc::new(RefCell::new(2)).as_pointer(),) {
                (__tmp_13,) => {
                    ({
                        (*m2.borrow_mut()).subscript_move(
                            __tmp_13,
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
        Tracked::new_1({ 1 }),
        Tracked::new_1({ 2 }),
        Tracked::new_1({ 3 }),
    ])));
    cpp_swap!(arr.decay().offset(0), arr.decay().offset(2));
    assert!(
        ({
            ({ (*arr.borrow())[(0) as usize].v } == 3) && ({ (*arr.borrow())[(2) as usize].v } == 1)
        })
    );
    cpp_swap!(arr.decay().offset(1), arr.decay().offset(1));
    assert!(({ ({ (*arr.borrow())[(1) as usize].v } == 2) }));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let vec_: Value<Vec<Tracked>> = Rc::new(RefCell::new(Vec::new()));
    {
        let mut __tmp_14 = { Tracked::new_1({ 4 }) };
        (*vec_.borrow_mut()).push(__tmp_14);
    };
    {
        let mut __tmp_15 = { Tracked::new_1({ 5 }) };
        (*vec_.borrow_mut()).push(__tmp_15);
    };
    cpp_swap!(vec_.decay().offset(0_usize), vec_.decay().offset(1_usize));
    assert!(({ ({ (*vec_.borrow())[0_usize].v } == 5) && ({ (*vec_.borrow())[1_usize].v } == 4) }));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let pairs: Value<Box<[Pair]>> = Rc::new(RefCell::new(Box::new([
        Pair {
            x: Tracked::new_1({ 6 }),
            y: Tracked::new_1({ 7 }),
        },
        Pair {
            x: Tracked::new_1({ 8 }),
            y: Tracked::new_1({ 9 }),
        },
    ])));
    let p: Value<Pair> = Rc::new(RefCell::new(Pair {
        x: Tracked::new_1({ 10 }),
        y: Tracked::new_1({ 11 }),
    }));
    cpp_swap!(
        field_ptr!(pairs.decay().offset(0), x),
        field_ptr!(p.as_pointer(), y)
    );
    assert!(({ ({ (*pairs.borrow())[(0) as usize].x.v } == 11) && ({ (*p.borrow()).y.v } == 6) }));
    cpp_swap!(pairs.decay().offset(0), pairs.decay().offset(1));
    assert!(
        ({
            ({ (*pairs.borrow())[(0) as usize].x.v } == 8)
                && ({ (*pairs.borrow())[(1) as usize].x.v } == 11)
        })
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    cpp_swap!(field_ptr!(p.as_pointer(), x), field_ptr!(p.as_pointer(), y));
    assert!(({ ({ (*p.borrow()).x.v } == 6) && ({ (*p.borrow()).y.v } == 10) }));
    cpp_swap!(
        field_ptr!(pairs.decay().offset(0), x),
        field_ptr!(pairs.decay().offset(1), y)
    );
    assert!(
        ({
            ({ (*pairs.borrow())[(0) as usize].x.v } == 7)
                && ({ (*pairs.borrow())[(1) as usize].y.v } == 8)
        })
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let arrays: Value<Arrays> = Rc::new(RefCell::new(<Arrays>::default()));
    field!(array_elem!(arrays.as_pointer(), a, 0), v).write(1);
    field!(array_elem!(arrays.as_pointer(), b, 1), v).write(2);
    cpp_swap!(
        array_field_ptr!(arrays.as_pointer(), a).offset((0) as isize),
        array_field_ptr!(arrays.as_pointer(), b).offset((1) as isize)
    );
    assert!(
        (array_elem!(arrays.as_pointer(), a, 0).with(|__s| __s.v) == 2)
            && (array_elem!(arrays.as_pointer(), b, 1).with(|__s| __s.v) == 1)
    );
    cpp_swap!(
        array_field_ptr!(arrays.as_pointer(), a).offset((0) as isize),
        array_field_ptr!(arrays.as_pointer(), a).offset((1) as isize)
    );
    assert!(
        (array_elem!(arrays.as_pointer(), a, 0).with(|__s| __s.v) == 0)
            && (array_elem!(arrays.as_pointer(), a, 1).with(|__s| __s.v) == 2)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let grid: Value<Vec<Vec<Tracked>>> =
        Rc::new(RefCell::new(Vec::from_fn(2_usize, |_| Default::default())));
    match (grid.decay().offset(0_usize), { Tracked::new_1({ 1 }) }) {
        (__tmp_16, mut __tmp_17) => {
            __tmp_16.with_mut(|__v: &mut Vec<Tracked>| __v.push(__tmp_17));
        }
    };
    match (grid.decay().offset(0_usize), { Tracked::new_1({ 2 }) }) {
        (__tmp_18, mut __tmp_19) => {
            __tmp_18.with_mut(|__v: &mut Vec<Tracked>| __v.push(__tmp_19));
        }
    };
    match (grid.decay().offset(1_usize), { Tracked::new_1({ 3 }) }) {
        (__tmp_20, mut __tmp_21) => {
            __tmp_20.with_mut(|__v: &mut Vec<Tracked>| __v.push(__tmp_21));
        }
    };
    cpp_swap!(
        grid.decay().offset(0_usize).decay().offset(1_usize),
        grid.decay().offset(1_usize).decay().offset(0_usize)
    );
    assert!(
        (index!(elem!(grid.decay(), 0_usize), 1_usize).with(|__s| __s.v) == 3)
            && (index!(elem!(grid.decay(), 1_usize), 0_usize).with(|__s| __s.v) == 2)
    );
    cpp_swap!(grid.decay().offset(0_usize), grid.decay().offset(1_usize));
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
        let _o: Value<Tracked> = Rc::new(RefCell::new(Tracked::new_1({ 1 })));
        TrackedImpl::move_assign(
            &match (Rc::new(RefCell::new(1)).as_pointer(),) {
                (__tmp_22,) => {
                    ({
                        (*maps.borrow_mut())[(0) as usize].subscript_move(
                            __tmp_22,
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
        let _o: Value<Tracked> = Rc::new(RefCell::new(Tracked::new_1({ 2 })));
        TrackedImpl::move_assign(
            &match (Rc::new(RefCell::new(2)).as_pointer(),) {
                (__tmp_23,) => {
                    ({
                        (*maps.borrow_mut())[(1) as usize].subscript_move(
                            __tmp_23,
                            |__k| cpp_move!(__k),
                            || <Tracked>::default(),
                        )
                    })
                }
            },
            _o.as_pointer(),
        )
    });
    cpp_swap!(maps.decay().offset(0), maps.decay().offset(1));
    assert!(
        ((*maps.borrow())[(0) as usize].len() == 1_usize)
            && (match (Rc::new(RefCell::new(2)).as_pointer(),) {
                (__tmp_24,) => {
                    ({
                        (*maps.borrow_mut())[(0) as usize].subscript_move(
                            __tmp_24,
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
                (__tmp_25,) => {
                    ({
                        (*maps.borrow_mut())[(1) as usize].subscript_move(
                            __tmp_25,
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
    let c1: Value<CopyOnly> = Rc::new(RefCell::new(CopyOnly::new({ 1 })));
    let _dtor_c1 = std::mem::DropGuard::new(c1.clone(), |__p| __p.as_pointer().destructor());
    let c2: Value<CopyOnly> = Rc::new(RefCell::new(CopyOnly::new({ 2 })));
    let _dtor_c2 = std::mem::DropGuard::new(c2.clone(), |__p| __p.as_pointer().destructor());
    cpp_swap!(c1.as_pointer(), c2.as_pointer());
    assert!(({ ({ (*c1.borrow()).v } == 2) && ({ (*c2.borrow()).v } == 1) }));
    assert!(
        (copy_only_copies_1.with(|rc| *rc.borrow()) == 3)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 1)
    );
    let cp: Value<CopyOnlyPair> = Rc::new(RefCell::new(CopyOnlyPair {
        x: CopyOnly::new({ 3 }),
        y: CopyOnly::new({ 4 }),
    }));
    let _dtor_cp = std::mem::DropGuard::new(cp.clone(), |__p| __p.as_pointer().destructor());
    cpp_swap!(
        field_ptr!(cp.as_pointer(), x),
        field_ptr!(cp.as_pointer(), y)
    );
    assert!(({ ({ (*cp.borrow()).x.v } == 4) && ({ (*cp.borrow()).y.v } == 3) }));
    assert!(
        (copy_only_copies_1.with(|rc| *rc.borrow()) == 6)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 2)
    );
    let carr: Value<Box<[CopyOnly]>> = Rc::new(RefCell::new(Box::new([
        CopyOnly::new({ 5 }),
        CopyOnly::new({ 6 }),
    ])));
    cpp_swap!(carr.decay().offset(0), carr.decay().offset(1));
    assert!(
        ({
            ({ (*carr.borrow())[(0) as usize].v } == 6)
                && ({ (*carr.borrow())[(1) as usize].v } == 5)
        })
    );
    assert!(
        (copy_only_copies_1.with(|rc| *rc.borrow()) == 9)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 3)
    );
    let mv1: Value<Moved> = Rc::new(RefCell::new(Moved::new({ 1 })));
    let _dtor_mv1 = std::mem::DropGuard::new(mv1.clone(), |__p| __p.as_pointer().destructor());
    let mv2: Value<Moved> = Rc::new(RefCell::new(Moved::new({ 2 })));
    let _dtor_mv2 = std::mem::DropGuard::new(mv2.clone(), |__p| __p.as_pointer().destructor());
    cpp_swap!(mv1.as_pointer(), mv2.as_pointer());
    assert!(({ ({ (*mv1.borrow()).v } == 2) && ({ (*mv2.borrow()).v } == 1) }));
    assert!(({ swapped_once_6() }));
    let mp: Value<MovedPair> = Rc::new(RefCell::new(MovedPair {
        x: Moved::new({ 3 }),
        y: Moved::new({ 4 }),
    }));
    let _dtor_mp = std::mem::DropGuard::new(mp.clone(), |__p| __p.as_pointer().destructor());
    cpp_swap!(
        field_ptr!(mp.as_pointer(), x),
        field_ptr!(mp.as_pointer(), y)
    );
    assert!(({ ({ (*mp.borrow()).x.v } == 4) && ({ (*mp.borrow()).y.v } == 3) }));
    assert!(({ swapped_once_6() }));
    let marr: Value<Box<[Moved]>> = Rc::new(RefCell::new(Box::new([
        Moved::new({ 5 }),
        Moved::new({ 6 }),
    ])));
    cpp_swap!(marr.decay().offset(0), marr.decay().offset(1));
    assert!(
        ({
            ({ (*marr.borrow())[(0) as usize].v } == 6)
                && ({ (*marr.borrow())[(1) as usize].v } == 5)
        })
    );
    assert!(({ swapped_once_6() }));
    cpp_swap!(mv1.as_pointer(), mv1.as_pointer());
    assert!(({ ({ (*mv1.borrow()).v } == 2) }));
    assert!(({ swapped_once_6() }));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let o1: Value<Owner> = Rc::new(RefCell::new(Owner {
        p: Some(Rc::new(RefCell::new(1))),
    }));
    let o2: Value<Owner> = Rc::new(RefCell::new(Owner {
        p: Some(Rc::new(RefCell::new(2))),
    }));
    cpp_swap!(o1.as_pointer(), o2.as_pointer());
    assert!(
        ((({ { (*o1.borrow()).p.clone() } }).as_pointer().read()) == 2)
            && ((({ { (*o2.borrow()).p.clone() } }).as_pointer().read()) == 1)
    );
    return copies_0.with(|rc| *rc.borrow());
}
pub trait ArraysImpl {
    fn copy_assign(&self, _a0: Ptr<Arrays>) -> Ptr<Arrays>;
    fn move_assign(&self, _a0: Ptr<Arrays>) -> Ptr<Arrays>;
}
impl ArraysImpl for Ptr<Arrays> {
    fn copy_assign(&self, _a0: Ptr<Arrays>) -> Ptr<Arrays> {
        {
            let mut __i0: usize = 0_usize;
            'loop_: while (__i0 != 2_usize) {
                'for_body: {
                    ({
                        let _o: Ptr<Tracked> = array_field_ptr!(_a0, a).offset((__i0) as isize);
                        TrackedImpl::copy_assign(
                            &array_field_ptr!((*self), a).offset((__i0) as isize),
                            _o,
                        )
                    });
                }
                __i0.prefix_inc();
            }
        }
        {
            let mut __i0: usize = 0_usize;
            'loop_: while (__i0 != 2_usize) {
                'for_body: {
                    ({
                        let _o: Ptr<Tracked> = array_field_ptr!(_a0, b).offset((__i0) as isize);
                        TrackedImpl::copy_assign(
                            &array_field_ptr!((*self), b).offset((__i0) as isize),
                            _o,
                        )
                    });
                }
                __i0.prefix_inc();
            }
        }
        return (*self).clone();
    }
    fn move_assign(&self, _a0: Ptr<Arrays>) -> Ptr<Arrays> {
        {
            let mut __i0: usize = 0_usize;
            'loop_: while (__i0 != 2_usize) {
                'for_body: {
                    ({
                        let _o: Ptr<Tracked> = array_field_ptr!(_a0, a).offset((__i0) as isize);
                        TrackedImpl::move_assign(
                            &array_field_ptr!((*self), a).offset((__i0) as isize),
                            _o,
                        )
                    });
                }
                __i0.prefix_inc();
            }
        }
        {
            let mut __i0: usize = 0_usize;
            'loop_: while (__i0 != 2_usize) {
                'for_body: {
                    ({
                        let _o: Ptr<Tracked> = array_field_ptr!(_a0, b).offset((__i0) as isize);
                        TrackedImpl::move_assign(
                            &array_field_ptr!((*self), b).offset((__i0) as isize),
                            _o,
                        )
                    });
                }
                __i0.prefix_inc();
            }
        }
        return (*self).clone();
    }
}
pub trait CopyOnlyImpl {
    fn destructor(&self);
    fn copy_assign(&self, o: Ptr<CopyOnly>) -> Ptr<CopyOnly>;
}
impl CopyOnlyImpl for Ptr<CopyOnly> {
    fn destructor(&self) {
        (*copy_only_dtors_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
    fn copy_assign(&self, o: Ptr<CopyOnly>) -> Ptr<CopyOnly> {
        field!((*self), v).write({ o.with(|__s| __s.v) });
        (*copy_only_copies_1.with(Value::clone).borrow_mut()).prefix_inc();
        return (*self).clone();
    }
}
pub trait CopyOnlyPairImpl {
    fn copy_assign(&self, _a0: Ptr<CopyOnlyPair>) -> Ptr<CopyOnlyPair>;
    fn destructor(&self);
}
impl CopyOnlyPairImpl for Ptr<CopyOnlyPair> {
    fn copy_assign(&self, _a0: Ptr<CopyOnlyPair>) -> Ptr<CopyOnlyPair> {
        ({
            let _o: Ptr<CopyOnly> = field_ptr!(_a0, x);
            CopyOnlyImpl::copy_assign(&field_ptr!((*self), x), _o)
        });
        ({
            let _o: Ptr<CopyOnly> = field_ptr!(_a0, y);
            CopyOnlyImpl::copy_assign(&field_ptr!((*self), y), _o)
        });
        return (*self).clone();
    }
    fn destructor(&self) {
        field_ptr!(self, y).destructor();
        field_ptr!(self, x).destructor();
    }
}
pub trait MovedImpl {
    fn copy_assign(&self, o: Ptr<Moved>) -> Ptr<Moved>;
    fn move_assign(&self, o: Ptr<Moved>) -> Ptr<Moved>;
    fn destructor(&self);
}
impl MovedImpl for Ptr<Moved> {
    fn copy_assign(&self, o: Ptr<Moved>) -> Ptr<Moved> {
        field!((*self), v).write({ o.with(|__s| __s.v) });
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return (*self).clone();
    }
    fn move_assign(&self, o: Ptr<Moved>) -> Ptr<Moved> {
        field!((*self), v).write({ o.with(|__s| __s.v) });
        field!(o, v).write(-1_i32);
        (*move_assigns_4.with(Value::clone).borrow_mut()).prefix_inc();
        return (*self).clone();
    }
    fn destructor(&self) {
        (*moved_dtors_5.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub trait MovedPairImpl {
    fn copy_assign(&self, _a0: Ptr<MovedPair>) -> Ptr<MovedPair>;
    fn move_assign(&self, _a0: Ptr<MovedPair>) -> Ptr<MovedPair>;
    fn destructor(&self);
}
impl MovedPairImpl for Ptr<MovedPair> {
    fn copy_assign(&self, _a0: Ptr<MovedPair>) -> Ptr<MovedPair> {
        ({
            let _o: Ptr<Moved> = field_ptr!(_a0, x);
            MovedImpl::copy_assign(&field_ptr!((*self), x), _o)
        });
        ({
            let _o: Ptr<Moved> = field_ptr!(_a0, y);
            MovedImpl::copy_assign(&field_ptr!((*self), y), _o)
        });
        return (*self).clone();
    }
    fn move_assign(&self, _a0: Ptr<MovedPair>) -> Ptr<MovedPair> {
        ({
            let _o: Ptr<Moved> = field_ptr!(_a0, x);
            MovedImpl::move_assign(&field_ptr!((*self), x), _o)
        });
        ({
            let _o: Ptr<Moved> = field_ptr!(_a0, y);
            MovedImpl::move_assign(&field_ptr!((*self), y), _o)
        });
        return (*self).clone();
    }
    fn destructor(&self) {
        field_ptr!(self, y).destructor();
        field_ptr!(self, x).destructor();
    }
}
pub trait OwnerImpl {
    fn move_assign(&self, _a0: Ptr<Owner>) -> Ptr<Owner>;
}
impl OwnerImpl for Ptr<Owner> {
    fn move_assign(&self, _a0: Ptr<Owner>) -> Ptr<Owner> {
        field!((*self), p).with_mut(|__b0| {
            (*__b0) = field!(_a0, p).with_mut(|__v: &mut Option<Value<i32>>| __v.take());
        });
        return (*self).clone();
    }
}
pub trait PairImpl {
    fn copy_assign(&self, _a0: Ptr<Pair>) -> Ptr<Pair>;
    fn move_assign(&self, _a0: Ptr<Pair>) -> Ptr<Pair>;
}
impl PairImpl for Ptr<Pair> {
    fn copy_assign(&self, _a0: Ptr<Pair>) -> Ptr<Pair> {
        ({
            let _o: Ptr<Tracked> = field_ptr!(_a0, x);
            TrackedImpl::copy_assign(&field_ptr!((*self), x), _o)
        });
        ({
            let _o: Ptr<Tracked> = field_ptr!(_a0, y);
            TrackedImpl::copy_assign(&field_ptr!((*self), y), _o)
        });
        return (*self).clone();
    }
    fn move_assign(&self, _a0: Ptr<Pair>) -> Ptr<Pair> {
        ({
            let _o: Ptr<Tracked> = field_ptr!(_a0, x);
            TrackedImpl::move_assign(&field_ptr!((*self), x), _o)
        });
        ({
            let _o: Ptr<Tracked> = field_ptr!(_a0, y);
            TrackedImpl::move_assign(&field_ptr!((*self), y), _o)
        });
        return (*self).clone();
    }
}
pub trait TrackedImpl {
    fn copy_assign(&self, o: Ptr<Tracked>) -> Ptr<Tracked>;
    fn move_assign(&self, o: Ptr<Tracked>) -> Ptr<Tracked>;
}
impl TrackedImpl for Ptr<Tracked> {
    fn copy_assign(&self, o: Ptr<Tracked>) -> Ptr<Tracked> {
        field!((*self), v).write({ o.with(|__s| __s.v) });
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return (*self).clone();
    }
    fn move_assign(&self, o: Ptr<Tracked>) -> Ptr<Tracked> {
        field!((*self), v).write({ o.with(|__s| __s.v) });
        return (*self).clone();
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
