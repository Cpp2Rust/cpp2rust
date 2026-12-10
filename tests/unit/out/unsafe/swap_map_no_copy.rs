#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Swappable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3, LvalueRef<Const<Tracked >>)]
#[constructor(constructor_4, RvalueRef<Tracked >)]
pub struct Tracked {
    pub v: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<Tracked>>) {
        let o = (o.as_ptr() as *const Tracked);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_4(this: *mut Self, o: RvalueRef<Tracked>) {
        let o = (o.as_ptr() as *mut Tracked);
        (&raw mut (*this).v).write((*o).v);
    }
}
impl CopyAssignable for Tracked {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRef<Const<Tracked>>) -> *mut Tracked {
        let o = (o.as_ptr() as *const Tracked);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
        return &mut (*this);
    }
}
impl MoveAssignable for Tracked {
    unsafe fn move_assign(this: *mut Self, o: RvalueRef<Tracked>) -> *mut Tracked {
        let o = (o.as_ptr() as *mut Tracked);
        (*this).v = (*o).v;
        return &mut (*this);
    }
}
impl Default for Tracked {
    fn default() -> Self {
        unsafe { Tracked { v: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Pair {
    pub x: Tracked,
    pub y: Tracked,
}
impl Pair {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Pair {
    fn default() -> Self {
        unsafe {
            Pair {
                x: <Tracked>::default(),
                y: <Tracked>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Arrays {
    pub a: [Tracked; 2],
    pub b: [Tracked; 2],
}
impl Arrays {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Arrays {
    fn default() -> Self {
        unsafe {
            Arrays {
                a: std::array::from_fn::<_, 2, _>(|_| <Tracked>::default()),
                b: std::array::from_fn::<_, 2, _>(|_| <Tracked>::default()),
            }
        }
    }
}
pub static mut copy_only_copies_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copy_only_dtors_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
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
pub struct CopyOnly {
    pub v: i32,
}
impl CopyOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<CopyOnly>>) {
        let o = (o.as_ptr() as *const CopyOnly);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)).prefix_inc();
    }
}
impl Destructible for CopyOnly {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)).prefix_inc();
    }
}
impl CopyAssignable for CopyOnly {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRef<Const<CopyOnly>>) -> *mut CopyOnly {
        let o = (o.as_ptr() as *const CopyOnly);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)).prefix_inc();
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct CopyOnlyPair {
    #[destroy]
    pub x: CopyOnly,
    #[destroy]
    pub y: CopyOnly,
}
impl CopyOnlyPair {}
pub static mut moves_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut move_assigns_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moved_dtors_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, DefaultConstructible, Swappable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Moved >>)]
#[constructor(constructor_3, RvalueRef<Moved >)]
pub struct Moved {
    pub v: i32,
}
impl Moved {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Moved>>) {
        let o = (o.as_ptr() as *const Moved);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Moved>) {
        let o = (o.as_ptr() as *mut Moved);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)).prefix_inc();
    }
}
impl CopyAssignable for Moved {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRef<Const<Moved>>) -> *mut Moved {
        let o = (o.as_ptr() as *const Moved);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
        return &mut (*this);
    }
}
impl MoveAssignable for Moved {
    unsafe fn move_assign(this: *mut Self, o: RvalueRef<Moved>) -> *mut Moved {
        let o = (o.as_ptr() as *mut Moved);
        (*this).v = (*o).v;
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_4)).prefix_inc();
        return &mut (*this);
    }
}
impl Destructible for Moved {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moved_dtors_5)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct MovedPair {
    #[destroy]
    pub x: Moved,
    #[destroy]
    pub y: Moved,
}
impl MovedPair {}
pub unsafe fn swapped_once_6() -> bool {
    let mut ok: bool = (((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (1))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_4)) == (2)))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moved_dtors_5)) == (1));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_4)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moved_dtors_5)) = 0;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moved_dtors_5))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_4))
    };
    return ok;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Owner {
    pub p: Option<Box<i32>>,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).p).write(None);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Tracked::constructor_2(1));
    object!(b, Tracked::constructor_2(2));
    Swappable::swap((&mut a).bind_lvalue(), (&mut b).bind_lvalue());
    assert!(((a.v) == (2)) && ((b.v) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut m1: Map<i32, (i32, Tracked)> = Map::new();
    {
        let mut __tmp_0: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_1: i32;
        ({
            Tracked::constructor_2(&raw mut __tmp_0, 10);
            assign!(
                (*m1.subscript_move(
                    {
                        __tmp_1 = 1;
                        &mut __tmp_1
                    },
                    || <Tracked>::default_constructed()
                )) = RvalueRef(__tmp_0)
            )
        })
    };
    {
        let mut __tmp_2: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_3: i32;
        ({
            Tracked::constructor_2(&raw mut __tmp_2, 20);
            assign!(
                (*m1.subscript_move(
                    {
                        __tmp_3 = 2;
                        &mut __tmp_3
                    },
                    || <Tracked>::default_constructed()
                )) = RvalueRef(__tmp_2)
            )
        })
    };
    let mut m2: Map<i32, (i32, Tracked)> = Map::new();
    {
        let mut __tmp_4: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_5: i32;
        ({
            Tracked::constructor_2(&raw mut __tmp_4, 30);
            assign!(
                (*m2.subscript_move(
                    {
                        __tmp_5 = 3;
                        &mut __tmp_5
                    },
                    || <Tracked>::default_constructed()
                )) = RvalueRef(__tmp_4)
            )
        })
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let mut __tmp_6: i32;
        let mut __tmp_7: i32;
        Swappable::swap(
            (&mut (*m1.subscript_move(
                {
                    __tmp_6 = 1;
                    &mut __tmp_6
                },
                || <Tracked>::default_constructed(),
            )))
                .bind_lvalue(),
            (&mut (*m1.subscript_move(
                {
                    __tmp_7 = 2;
                    &mut __tmp_7
                },
                || <Tracked>::default_constructed(),
            )))
                .bind_lvalue(),
        )
    };
    {
        let mut __tmp_8: i32;
        let mut __tmp_9: i32;
        assert!(
            (((*m1.subscript_move(
                {
                    __tmp_8 = 1;
                    &mut __tmp_8
                },
                || <Tracked>::default_constructed()
            ))
            .v) == (20))
                && (((*m1.subscript_move(
                    {
                        __tmp_9 = 2;
                        &mut __tmp_9
                    },
                    || <Tracked>::default_constructed()
                ))
                .v) == (10))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    Swappable::swap((&mut m1).bind_lvalue(), (&mut m2).bind_lvalue());
    {
        let mut __tmp_10: i32;
        assert!(
            ((m1.len()) == (1_usize))
                && (((*m1.subscript_move(
                    {
                        __tmp_10 = 3;
                        &mut __tmp_10
                    },
                    || <Tracked>::default_constructed()
                ))
                .v) == (30))
        )
    };
    {
        let mut __tmp_11: i32;
        let mut __tmp_12: i32;
        assert!(
            (((m2.len()) == (2_usize))
                && (((*m2.subscript_move(
                    {
                        __tmp_11 = 1;
                        &mut __tmp_11
                    },
                    || <Tracked>::default_constructed()
                ))
                .v) == (20)))
                && (((*m2.subscript_move(
                    {
                        __tmp_12 = 2;
                        &mut __tmp_12
                    },
                    || <Tracked>::default_constructed()
                ))
                .v) == (10))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut arr: [Tracked; 3] = ZeroInitialization::zero_init();
    {
        Tracked::constructor_2(&raw mut (*&raw mut arr)[0], 1);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[1], 2);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[2], 3);
    };
    Swappable::swap(
        (&mut arr[(0) as usize]).bind_lvalue(),
        (&mut arr[(2) as usize]).bind_lvalue(),
    );
    assert!(((arr[(0) as usize].v) == (3)) && ((arr[(2) as usize].v) == (1)));
    Swappable::swap(
        (&mut arr[(1) as usize]).bind_lvalue(),
        (&mut arr[(1) as usize]).bind_lvalue(),
    );
    assert!(((arr[(1) as usize].v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    object!(vec_, CxxVector<Tracked>, |vec_| {
        DefaultConstructible::default_constructor((vec_))
    });
    {
        let mut __tmp_13: i32;
        {
            let mut __init: Tracked = {
                let mut __v: Tracked = ZeroInitialization::zero_init();
                Tracked::constructor_2(
                    &raw mut __v,
                    (*{
                        __tmp_13 = 4;
                        &mut __tmp_13
                    }),
                );
                __v
            };
            let __elem = CxxVector::emplace_back(
                (&mut vec_).bind_lvalue(),
                (RvalueRef::<Tracked>::bind(&raw mut __init),),
            );
            Destructible::destroy(&raw mut __init);
            &mut *__elem
        }
    };
    {
        let mut __tmp_14: i32;
        {
            let mut __init: Tracked = {
                let mut __v: Tracked = ZeroInitialization::zero_init();
                Tracked::constructor_2(
                    &raw mut __v,
                    (*{
                        __tmp_14 = 5;
                        &mut __tmp_14
                    }),
                );
                __v
            };
            let __elem = CxxVector::emplace_back(
                (&mut vec_).bind_lvalue(),
                (RvalueRef::<Tracked>::bind(&raw mut __init),),
            );
            Destructible::destroy(&raw mut __init);
            &mut *__elem
        }
    };
    Swappable::swap(
        (&mut *CxxVector::element((&mut vec_).bind_lvalue(), 0_usize)).bind_lvalue(),
        (&mut *CxxVector::element((&mut vec_).bind_lvalue(), 1_usize)).bind_lvalue(),
    );
    assert!(
        (((*CxxVector::element((&mut vec_).bind_lvalue(), 0_usize)).v) == (5))
            && (((*CxxVector::element((&mut vec_).bind_lvalue(), 1_usize)).v) == (4))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut pairs: [Pair; 2] = ZeroInitialization::zero_init();
    {
        {
            Tracked::constructor_2(&raw mut (*&raw mut (*&raw mut pairs)[0]).x, 6);
            Tracked::constructor_2(&raw mut (*&raw mut (*&raw mut pairs)[0]).y, 7);
        };
        {
            Tracked::constructor_2(&raw mut (*&raw mut (*&raw mut pairs)[1]).x, 8);
            Tracked::constructor_2(&raw mut (*&raw mut (*&raw mut pairs)[1]).y, 9);
        };
    };
    object!(p, Pair, |p| {
        Tracked::constructor_2(&raw mut (*p).x, 10);
        Tracked::constructor_2(&raw mut (*p).y, 11);
    });
    Swappable::swap(
        (&mut (*&mut pairs[(0) as usize]).x).bind_lvalue(),
        (&mut (*&mut p).y).bind_lvalue(),
    );
    assert!(((pairs[(0) as usize].x.v) == (11)) && ((p.y.v) == (6)));
    Swappable::swap(
        (&mut pairs[(0) as usize]).bind_lvalue(),
        (&mut pairs[(1) as usize]).bind_lvalue(),
    );
    assert!(((pairs[(0) as usize].x.v) == (8)) && ((pairs[(1) as usize].x.v) == (11)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    Swappable::swap(
        (&mut (*&mut p).x).bind_lvalue(),
        (&mut (*&mut p).y).bind_lvalue(),
    );
    assert!(((p.x.v) == (6)) && ((p.y.v) == (10)));
    Swappable::swap(
        (&mut (*&mut pairs[(0) as usize]).x).bind_lvalue(),
        (&mut (*&mut pairs[(1) as usize]).y).bind_lvalue(),
    );
    assert!(((pairs[(0) as usize].x.v) == (7)) && ((pairs[(1) as usize].y.v) == (8)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut arrays: Arrays = <Arrays>::default();
    arrays.a[(0) as usize].v = 1;
    arrays.b[(1) as usize].v = 2;
    Swappable::swap(
        (&mut arrays.a[(0) as usize]).bind_lvalue(),
        (&mut arrays.b[(1) as usize]).bind_lvalue(),
    );
    assert!(((arrays.a[(0) as usize].v) == (2)) && ((arrays.b[(1) as usize].v) == (1)));
    Swappable::swap(
        (&mut arrays.a[(0) as usize]).bind_lvalue(),
        (&mut arrays.a[(1) as usize]).bind_lvalue(),
    );
    assert!(((arrays.a[(0) as usize].v) == (0)) && ((arrays.a[(1) as usize].v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    object!(grid, CxxVector<CxxVector<Tracked>>, |grid| {
        Constructor::constructor((grid), (2_usize,))
    });
    {
        let mut __tmp_15: i32;
        {
            let mut __init: Tracked = {
                let mut __v: Tracked = ZeroInitialization::zero_init();
                Tracked::constructor_2(
                    &raw mut __v,
                    (*{
                        __tmp_15 = 1;
                        &mut __tmp_15
                    }),
                );
                __v
            };
            let __elem = CxxVector::emplace_back(
                (&mut *CxxVector::element((&mut grid).bind_lvalue(), 0_usize)).bind_lvalue(),
                (RvalueRef::<Tracked>::bind(&raw mut __init),),
            );
            Destructible::destroy(&raw mut __init);
            &mut *__elem
        }
    };
    {
        let mut __tmp_16: i32;
        {
            let mut __init: Tracked = {
                let mut __v: Tracked = ZeroInitialization::zero_init();
                Tracked::constructor_2(
                    &raw mut __v,
                    (*{
                        __tmp_16 = 2;
                        &mut __tmp_16
                    }),
                );
                __v
            };
            let __elem = CxxVector::emplace_back(
                (&mut *CxxVector::element((&mut grid).bind_lvalue(), 0_usize)).bind_lvalue(),
                (RvalueRef::<Tracked>::bind(&raw mut __init),),
            );
            Destructible::destroy(&raw mut __init);
            &mut *__elem
        }
    };
    {
        let mut __tmp_17: i32;
        {
            let mut __init: Tracked = {
                let mut __v: Tracked = ZeroInitialization::zero_init();
                Tracked::constructor_2(
                    &raw mut __v,
                    (*{
                        __tmp_17 = 3;
                        &mut __tmp_17
                    }),
                );
                __v
            };
            let __elem = CxxVector::emplace_back(
                (&mut *CxxVector::element((&mut grid).bind_lvalue(), 1_usize)).bind_lvalue(),
                (RvalueRef::<Tracked>::bind(&raw mut __init),),
            );
            Destructible::destroy(&raw mut __init);
            &mut *__elem
        }
    };
    Swappable::swap(
        (&mut *CxxVector::element(
            (&mut *CxxVector::element((&mut grid).bind_lvalue(), 0_usize)).bind_lvalue(),
            1_usize,
        ))
            .bind_lvalue(),
        (&mut *CxxVector::element(
            (&mut *CxxVector::element((&mut grid).bind_lvalue(), 1_usize)).bind_lvalue(),
            0_usize,
        ))
            .bind_lvalue(),
    );
    assert!(
        (((*CxxVector::element(
            (&mut *CxxVector::element((&mut grid).bind_lvalue(), 0_usize)).bind_lvalue(),
            1_usize
        ))
        .v) == (3))
            && (((*CxxVector::element(
                (&mut *CxxVector::element((&mut grid).bind_lvalue(), 1_usize)).bind_lvalue(),
                0_usize
            ))
            .v) == (2))
    );
    Swappable::swap(
        (&mut *CxxVector::element((&mut grid).bind_lvalue(), 0_usize)).bind_lvalue(),
        (&mut *CxxVector::element((&mut grid).bind_lvalue(), 1_usize)).bind_lvalue(),
    );
    assert!(
        ((CxxVector::size(
            (&mut *CxxVector::element((&mut grid).bind_lvalue(), 0_usize)).bind_lvalue_const()
        )) == (1_usize))
            && (((*CxxVector::element(
                (&mut *CxxVector::element((&mut grid).bind_lvalue(), 0_usize)).bind_lvalue(),
                0_usize
            ))
            .v) == (2))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut maps: [Map<i32, (i32, Tracked)>; 2] = std::array::from_fn::<_, 2, _>(|_| Map::new());
    {
        let mut __tmp_18: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_19: i32;
        ({
            Tracked::constructor_2(&raw mut __tmp_18, 1);
            assign!(
                (*maps[(0) as usize].subscript_move(
                    {
                        __tmp_19 = 1;
                        &mut __tmp_19
                    },
                    || <Tracked>::default_constructed()
                )) = RvalueRef(__tmp_18)
            )
        })
    };
    {
        let mut __tmp_20: Tracked = ZeroInitialization::zero_init();
        let mut __tmp_21: i32;
        ({
            Tracked::constructor_2(&raw mut __tmp_20, 2);
            assign!(
                (*maps[(1) as usize].subscript_move(
                    {
                        __tmp_21 = 2;
                        &mut __tmp_21
                    },
                    || <Tracked>::default_constructed()
                )) = RvalueRef(__tmp_20)
            )
        })
    };
    Swappable::swap(
        (&mut maps[(0) as usize]).bind_lvalue(),
        (&mut maps[(1) as usize]).bind_lvalue(),
    );
    {
        let mut __tmp_22: i32;
        assert!(
            ((maps[(0) as usize].len()) == (1_usize))
                && (((*maps[(0) as usize].subscript_move(
                    {
                        __tmp_22 = 2;
                        &mut __tmp_22
                    },
                    || <Tracked>::default_constructed()
                ))
                .v) == (2))
        )
    };
    {
        let mut __tmp_23: i32;
        assert!(
            ((maps[(1) as usize].len()) == (1_usize))
                && (((*maps[(1) as usize].subscript_move(
                    {
                        __tmp_23 = 1;
                        &mut __tmp_23
                    },
                    || <Tracked>::default_constructed()
                ))
                .v) == (1))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    object!(c1, CopyOnly::constructor_1(1));
    object!(c2, CopyOnly::constructor_1(2));
    Swappable::swap((&mut c1).bind_lvalue(), (&mut c2).bind_lvalue());
    assert!(((c1.v) == (2)) && ((c2.v) == (1)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (1))
    );
    object!(cp, CopyOnlyPair, |cp| {
        let mut __tmp_24: CopyOnly = ZeroInitialization::zero_init();
        let mut __tmp_24_dtor = None;
        let mut __tmp_25: CopyOnly = ZeroInitialization::zero_init();
        let mut __tmp_25_dtor = None;
        {
            {
                CopyOnly::constructor_1(&raw mut __tmp_24, 3);
                __tmp_24_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_24, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            {
                CopyOnly::constructor_1(&raw mut __tmp_25, 4);
                __tmp_25_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_25, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
        }
    });
    Swappable::swap(
        (&mut (*&mut cp).x).bind_lvalue(),
        (&mut (*&mut cp).y).bind_lvalue(),
    );
    assert!(((cp.x.v) == (4)) && ((cp.y.v) == (3)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (6))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (2))
    );
    let mut carr: [CopyOnly; 2] = ZeroInitialization::zero_init();
    {
        let mut __tmp_26: CopyOnly = ZeroInitialization::zero_init();
        let mut __tmp_26_dtor = None;
        let mut __tmp_27: CopyOnly = ZeroInitialization::zero_init();
        let mut __tmp_27_dtor = None;
        {
            {
                CopyOnly::constructor_1(&raw mut __tmp_26, 5);
                __tmp_26_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_26, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            {
                CopyOnly::constructor_1(&raw mut __tmp_27, 6);
                __tmp_27_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_27, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
        }
    };
    Swappable::swap(
        (&mut carr[(0) as usize]).bind_lvalue(),
        (&mut carr[(1) as usize]).bind_lvalue(),
    );
    assert!(((carr[(0) as usize].v) == (6)) && ((carr[(1) as usize].v) == (5)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (9))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (3))
    );
    object!(mv1, Moved::constructor_1(1));
    object!(mv2, Moved::constructor_1(2));
    Swappable::swap((&mut mv1).bind_lvalue(), (&mut mv2).bind_lvalue());
    assert!(((mv1.v) == (2)) && ((mv2.v) == (1)));
    assert!(swapped_once_6());
    object!(mp, MovedPair, |mp| {
        let mut __tmp_28: Moved = ZeroInitialization::zero_init();
        let mut __tmp_28_dtor = None;
        let mut __tmp_29: Moved = ZeroInitialization::zero_init();
        let mut __tmp_29_dtor = None;
        {
            {
                Moved::constructor_1(&raw mut __tmp_28, 3);
                __tmp_28_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_28, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            {
                Moved::constructor_1(&raw mut __tmp_29, 4);
                __tmp_29_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_29, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
        }
    });
    Swappable::swap(
        (&mut (*&mut mp).x).bind_lvalue(),
        (&mut (*&mut mp).y).bind_lvalue(),
    );
    assert!(((mp.x.v) == (4)) && ((mp.y.v) == (3)));
    assert!(swapped_once_6());
    let mut marr: [Moved; 2] = ZeroInitialization::zero_init();
    {
        let mut __tmp_30: Moved = ZeroInitialization::zero_init();
        let mut __tmp_30_dtor = None;
        let mut __tmp_31: Moved = ZeroInitialization::zero_init();
        let mut __tmp_31_dtor = None;
        {
            {
                Moved::constructor_1(&raw mut __tmp_30, 5);
                __tmp_30_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_30, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
            {
                Moved::constructor_1(&raw mut __tmp_31, 6);
                __tmp_31_dtor = Some(std::mem::DropGuard::new(&raw mut __tmp_31, |__p| unsafe {
                    Destructible::destroy(__p)
                }));
            };
        }
    };
    Swappable::swap(
        (&mut marr[(0) as usize]).bind_lvalue(),
        (&mut marr[(1) as usize]).bind_lvalue(),
    );
    assert!(((marr[(0) as usize].v) == (6)) && ((marr[(1) as usize].v) == (5)));
    assert!(swapped_once_6());
    Swappable::swap((&mut mv1).bind_lvalue(), (&mut mv1).bind_lvalue());
    assert!(((mv1.v) == (2)));
    assert!(swapped_once_6());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut o1: Owner = {
        let mut __tmp_32: i32;
        Owner {
            p: Some(Box::new(
                (*{
                    __tmp_32 = 1;
                    &mut __tmp_32
                }),
            )),
        }
    };
    let mut o2: Owner = {
        let mut __tmp_33: i32;
        Owner {
            p: Some(Box::new(
                (*{
                    __tmp_33 = 2;
                    &mut __tmp_33
                }),
            )),
        }
    };
    Swappable::swap((&mut o1).bind_lvalue(), (&mut o2).bind_lvalue());
    assert!(
        ((*o1
            .p
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (2))
            && ((*o2
                .p
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                == (1))
    );
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const copy_only_copies_1);
    std::cell::LazyCell::force(&*&raw const copy_only_dtors_2);
    std::cell::LazyCell::force(&*&raw const moves_3);
    std::cell::LazyCell::force(&*&raw const move_assigns_4);
    std::cell::LazyCell::force(&*&raw const moved_dtors_5);
}
