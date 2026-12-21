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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Tracked>>,
    ) -> LvalueRef<Tracked> {
        let this = (this.as_ptr() as *mut Tracked);
        let o = (o.as_ptr() as *const Tracked);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for Tracked {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Tracked>) -> LvalueRef<Tracked> {
        let this = (this.as_ptr() as *mut Tracked);
        let o = (o.as_ptr() as *mut Tracked);
        (*this).v = (*o).v;
        return LvalueRef::bind(&mut (*this));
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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Pair {
    pub x: Tracked,
    pub y: Tracked,
}
impl Pair {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Pair>>) {
        let _a0 = (_a0.as_ptr() as *const Pair);
        Tracked::constructor_3(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        Tracked::constructor_3(&raw mut (*this).y, LvalueRef::bind(&(*_a0).y));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Pair>) {
        let _a0 = (_a0.as_ptr() as *mut Pair);
        Tracked::constructor_4(&raw mut (*this).x, RvalueRef::bind(&mut (*_a0).x));
        Tracked::constructor_4(&raw mut (*this).y, RvalueRef::bind(&mut (*_a0).y));
    }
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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Arrays {
    pub a: [Tracked; 2],
    pub b: [Tracked; 2],
}
impl Arrays {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Arrays>>) {
        let _a0 = (_a0.as_ptr() as *const Arrays);
        for __tmp_0 in 0..2 {
            Tracked::constructor_3(
                &raw mut (*&raw mut (*this).a)[__tmp_0],
                LvalueRef::bind(&(*_a0).a[(__tmp_0)]),
            );
        }
        for __tmp_1 in 0..2 {
            Tracked::constructor_3(
                &raw mut (*&raw mut (*this).b)[__tmp_1],
                LvalueRef::bind(&(*_a0).b[(__tmp_1)]),
            );
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Arrays>) {
        let _a0 = (_a0.as_ptr() as *mut Arrays);
        for __tmp_2 in 0..2 {
            Tracked::constructor_4(
                &raw mut (*&raw mut (*this).a)[__tmp_2],
                RvalueRef::bind(&mut (*_a0).a[(__tmp_2)]),
            );
        }
        for __tmp_3 in 0..2 {
            Tracked::constructor_4(
                &raw mut (*&raw mut (*this).b)[__tmp_3],
                RvalueRef::bind(&mut (*_a0).b[(__tmp_3)]),
            );
        }
    }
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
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
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut CopyOnly);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)).prefix_inc();
    }
}
impl CopyAssignable for CopyOnly {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<CopyOnly>>,
    ) -> LvalueRef<CopyOnly> {
        let this = (this.as_ptr() as *mut CopyOnly);
        let o = (o.as_ptr() as *const CopyOnly);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct CopyOnlyPair {
    pub x: CopyOnly,
    pub y: CopyOnly,
}
impl CopyOnlyPair {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<CopyOnlyPair>>) {
        let _a0 = (_a0.as_ptr() as *const CopyOnlyPair);
        CopyOnly::constructor_2(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        CopyOnly::constructor_2(&raw mut (*this).y, LvalueRef::bind(&(*_a0).y));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<CopyOnlyPair>) {
        let _a0 = (_a0.as_ptr() as *mut CopyOnlyPair);
        CopyOnly::constructor_2(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        CopyOnly::constructor_2(&raw mut (*this).y, LvalueRef::bind(&(*_a0).y));
    }
}
pub static mut moves_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut move_assigns_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moved_dtors_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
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
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Moved>>) -> LvalueRef<Moved> {
        let this = (this.as_ptr() as *mut Moved);
        let o = (o.as_ptr() as *const Moved);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for Moved {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Moved>) -> LvalueRef<Moved> {
        let this = (this.as_ptr() as *mut Moved);
        let o = (o.as_ptr() as *mut Moved);
        (*this).v = (*o).v;
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_4)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for Moved {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Moved);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moved_dtors_5)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct MovedPair {
    pub x: Moved,
    pub y: Moved,
}
impl MovedPair {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<MovedPair>>) {
        let _a0 = (_a0.as_ptr() as *const MovedPair);
        Moved::constructor_2(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        Moved::constructor_2(&raw mut (*this).y, LvalueRef::bind(&(*_a0).y));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<MovedPair>) {
        let _a0 = (_a0.as_ptr() as *mut MovedPair);
        Moved::constructor_3(&raw mut (*this).x, RvalueRef::bind(&mut (*_a0).x));
        Moved::constructor_3(&raw mut (*this).y, RvalueRef::bind(&mut (*_a0).y));
    }
}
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Owner {
    pub p: Option<Box<i32>>,
}
impl Owner {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Owner>) {
        let _a0 = (_a0.as_ptr() as *mut Owner);
        (&raw mut (*this).p).write(((*_a0).p).take());
    }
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
    swap((&mut a).bind_lvalue(), (&mut b).bind_lvalue());
    assert!((((a.v) == (2)) && ((b.v) == (1))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut m1: Map<i32, (i32, Tracked)> = Map::new();
    let _dtor_m1 = std::mem::DropGuard::new(&raw mut m1, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        temporary!(__tmp_4: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_4, Tracked::constructor_2(&raw mut __tmp_4, 10));
            assign!(
                (*(((m1).subscript_move((&mut (1)), || <Tracked>::default_constructed())).as_ptr()
                    as *mut Tracked)) = RvalueRef(__tmp_4)
            )
        })
    };
    {
        temporary!(__tmp_5: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_5, Tracked::constructor_2(&raw mut __tmp_5, 20));
            assign!(
                (*(((m1).subscript_move((&mut (2)), || <Tracked>::default_constructed())).as_ptr()
                    as *mut Tracked)) = RvalueRef(__tmp_5)
            )
        })
    };
    let mut m2: Map<i32, (i32, Tracked)> = Map::new();
    let _dtor_m2 = std::mem::DropGuard::new(&raw mut m2, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        temporary!(__tmp_6: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_6, Tracked::constructor_2(&raw mut __tmp_6, 30));
            assign!(
                (*(((m2).subscript_move((&mut (3)), || <Tracked>::default_constructed())).as_ptr()
                    as *mut Tracked)) = RvalueRef(__tmp_6)
            )
        })
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    swap(
        (((m1).subscript_move((&mut (1)), || <Tracked>::default_constructed())).as_ptr()
            as *mut Tracked)
            .bind_lvalue(),
        (((m1).subscript_move((&mut (2)), || <Tracked>::default_constructed())).as_ptr()
            as *mut Tracked)
            .bind_lvalue(),
    );
    assert!(
        ((((*(((m1).subscript_move((&mut (1)), || <Tracked>::default_constructed())).as_ptr()
            as *mut Tracked))
            .v)
            == (20))
            && (((*(((m1).subscript_move((&mut (2)), || <Tracked>::default_constructed())).as_ptr()
                as *mut Tracked))
                .v) == (10)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    swap((&mut m1).bind_lvalue(), (&mut m2).bind_lvalue());
    assert!(
        ((((m1).len()) == (1_usize))
            && (((*(((m1).subscript_move((&mut (3)), || <Tracked>::default_constructed())).as_ptr()
                as *mut Tracked))
                .v) == (30)))
    );
    assert!(
        (((((m2).len()) == (2_usize))
            && (((*(((m2).subscript_move((&mut (1)), || <Tracked>::default_constructed())).as_ptr()
                as *mut Tracked))
                .v) == (20)))
            && (((*(((m2).subscript_move((&mut (2)), || <Tracked>::default_constructed())).as_ptr()
                as *mut Tracked))
                .v) == (10)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut arr: [Tracked; 3] = ZeroInitialization::zero_init();
    {
        Tracked::constructor_2(&raw mut (*&raw mut arr)[0], 1);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[1], 2);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[2], 3);
    };
    swap(
        (&mut arr[(0) as usize]).bind_lvalue(),
        (&mut arr[(2) as usize]).bind_lvalue(),
    );
    assert!((((arr[(0) as usize].v) == (3)) && ((arr[(2) as usize].v) == (1))));
    swap(
        (&mut arr[(1) as usize]).bind_lvalue(),
        (&mut arr[(1) as usize]).bind_lvalue(),
    );
    assert!(((arr[(1) as usize].v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    object!(vec_, (CxxVector<Tracked>), |vec_| Constructor::construct(
        (vec_),
        ()
    ));
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 4);
            __v
        };
        let __elem = CxxVector::emplace_back(
            (&mut vec_).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 5);
            __v
        };
        let __elem = CxxVector::emplace_back(
            (&mut vec_).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    swap(
        ((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize))).as_ptr() as *mut Tracked)
            .bind_lvalue(),
        ((CxxVector::element((&mut vec_).bind_lvalue(), (1_usize))).as_ptr() as *mut Tracked)
            .bind_lvalue(),
    );
    assert!(
        ((((*((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Tracked))
            .v)
            == (5))
            && (((*((CxxVector::element((&mut vec_).bind_lvalue(), (1_usize))).as_ptr()
                as *mut Tracked))
                .v)
                == (4)))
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
    object!(p, (Pair), |p| {
        Tracked::constructor_2(&raw mut (*p).x, 10);
        Tracked::constructor_2(&raw mut (*p).y, 11);
    });
    swap(
        (&mut pairs[(0) as usize].x).bind_lvalue(),
        (&mut p.y).bind_lvalue(),
    );
    assert!((((pairs[(0) as usize].x.v) == (11)) && ((p.y.v) == (6))));
    swap(
        (&mut pairs[(0) as usize]).bind_lvalue(),
        (&mut pairs[(1) as usize]).bind_lvalue(),
    );
    assert!((((pairs[(0) as usize].x.v) == (8)) && ((pairs[(1) as usize].x.v) == (11))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    swap((&mut p.x).bind_lvalue(), (&mut p.y).bind_lvalue());
    assert!((((p.x.v) == (6)) && ((p.y.v) == (10))));
    swap(
        (&mut pairs[(0) as usize].x).bind_lvalue(),
        (&mut pairs[(1) as usize].y).bind_lvalue(),
    );
    assert!((((pairs[(0) as usize].x.v) == (7)) && ((pairs[(1) as usize].y.v) == (8))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut arrays: Arrays = <Arrays>::default();
    arrays.a[(0) as usize].v = 1;
    arrays.b[(1) as usize].v = 2;
    swap(
        (&mut arrays.a[(0) as usize]).bind_lvalue(),
        (&mut arrays.b[(1) as usize]).bind_lvalue(),
    );
    assert!((((arrays.a[(0) as usize].v) == (2)) && ((arrays.b[(1) as usize].v) == (1))));
    swap(
        (&mut arrays.a[(0) as usize]).bind_lvalue(),
        (&mut arrays.a[(1) as usize]).bind_lvalue(),
    );
    assert!((((arrays.a[(0) as usize].v) == (0)) && ((arrays.a[(1) as usize].v) == (2))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    object!(grid, (CxxVector<CxxVector<Tracked>>), |grid| {
        Constructor::construct((grid), ((2_usize),))
    });
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 1);
            __v
        };
        let __elem = CxxVector::emplace_back(
            ((CxxVector::element((&mut grid).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<Tracked>)
                .bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 2);
            __v
        };
        let __elem = CxxVector::emplace_back(
            ((CxxVector::element((&mut grid).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<Tracked>)
                .bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 3);
            __v
        };
        let __elem = CxxVector::emplace_back(
            ((CxxVector::element((&mut grid).bind_lvalue(), (1_usize))).as_ptr()
                as *mut CxxVector<Tracked>)
                .bind_lvalue(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    swap(
        ((CxxVector::element(
            ((CxxVector::element((&mut grid).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<Tracked>)
                .bind_lvalue(),
            (1_usize),
        ))
        .as_ptr() as *mut Tracked)
            .bind_lvalue(),
        ((CxxVector::element(
            ((CxxVector::element((&mut grid).bind_lvalue(), (1_usize))).as_ptr()
                as *mut CxxVector<Tracked>)
                .bind_lvalue(),
            (0_usize),
        ))
        .as_ptr() as *mut Tracked)
            .bind_lvalue(),
    );
    assert!(
        ((((*((CxxVector::element(
            ((CxxVector::element((&mut grid).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<Tracked>)
                .bind_lvalue(),
            (1_usize)
        ))
        .as_ptr() as *mut Tracked))
            .v)
            == (3))
            && (((*((CxxVector::element(
                ((CxxVector::element((&mut grid).bind_lvalue(), (1_usize))).as_ptr()
                    as *mut CxxVector<Tracked>)
                    .bind_lvalue(),
                (0_usize)
            ))
            .as_ptr() as *mut Tracked))
                .v)
                == (2)))
    );
    swap(
        ((CxxVector::element((&mut grid).bind_lvalue(), (0_usize))).as_ptr()
            as *mut CxxVector<Tracked>)
            .bind_lvalue(),
        ((CxxVector::element((&mut grid).bind_lvalue(), (1_usize))).as_ptr()
            as *mut CxxVector<Tracked>)
            .bind_lvalue(),
    );
    assert!(
        (((CxxVector::size(
            ((CxxVector::element((&mut grid).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<Tracked>)
                .bind_lvalue_const()
        )) == (1_usize))
            && (((*((CxxVector::element(
                ((CxxVector::element((&mut grid).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut CxxVector<Tracked>)
                    .bind_lvalue(),
                (0_usize)
            ))
            .as_ptr() as *mut Tracked))
                .v)
                == (2)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut maps: [Map<i32, (i32, Tracked)>; 2] = std::array::from_fn::<_, 2, _>(|_| Map::new());
    let _dtor_maps = std::mem::DropGuard::new(&raw mut maps, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        temporary!(__tmp_7: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_7, Tracked::constructor_2(&raw mut __tmp_7, 1));
            assign!(
                (*(((maps[(0) as usize])
                    .subscript_move((&mut (1)), || <Tracked>::default_constructed()))
                .as_ptr() as *mut Tracked)) = RvalueRef(__tmp_7)
            )
        })
    };
    {
        temporary!(__tmp_8: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_8, Tracked::constructor_2(&raw mut __tmp_8, 2));
            assign!(
                (*(((maps[(1) as usize])
                    .subscript_move((&mut (2)), || <Tracked>::default_constructed()))
                .as_ptr() as *mut Tracked)) = RvalueRef(__tmp_8)
            )
        })
    };
    swap(
        (&mut maps[(0) as usize]).bind_lvalue(),
        (&mut maps[(1) as usize]).bind_lvalue(),
    );
    assert!(
        ((((maps[(0) as usize]).len()) == (1_usize))
            && (((*(((maps[(0) as usize])
                .subscript_move((&mut (2)), || <Tracked>::default_constructed()))
            .as_ptr() as *mut Tracked))
                .v)
                == (2)))
    );
    assert!(
        ((((maps[(1) as usize]).len()) == (1_usize))
            && (((*(((maps[(1) as usize])
                .subscript_move((&mut (1)), || <Tracked>::default_constructed()))
            .as_ptr() as *mut Tracked))
                .v)
                == (1)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    object!(c1, CopyOnly::constructor_1(1));
    object!(c2, CopyOnly::constructor_1(2));
    swap((&mut c1).bind_lvalue(), (&mut c2).bind_lvalue());
    assert!((((c1.v) == (2)) && ((c2.v) == (1))));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (1)))
    );
    object!(cp, (CopyOnlyPair), |cp| {
        CopyOnly::constructor_1(&raw mut (*cp).x, 3);
        CopyOnly::constructor_1(&raw mut (*cp).y, 4);
    });
    swap((&mut cp.x).bind_lvalue(), (&mut cp.y).bind_lvalue());
    assert!((((cp.x.v) == (4)) && ((cp.y.v) == (3))));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (6))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (2)))
    );
    let mut carr: [CopyOnly; 2] = ZeroInitialization::zero_init();
    {
        CopyOnly::constructor_1(&raw mut (*&raw mut carr)[0], 5);
        CopyOnly::constructor_1(&raw mut (*&raw mut carr)[1], 6);
    };
    let _dtor_carr = std::mem::DropGuard::new(&raw mut carr, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    swap(
        (&mut carr[(0) as usize]).bind_lvalue(),
        (&mut carr[(1) as usize]).bind_lvalue(),
    );
    assert!((((carr[(0) as usize].v) == (6)) && ((carr[(1) as usize].v) == (5))));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (9))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (3)))
    );
    object!(mv1, Moved::constructor_1(1));
    object!(mv2, Moved::constructor_1(2));
    swap((&mut mv1).bind_lvalue(), (&mut mv2).bind_lvalue());
    assert!((((mv1.v) == (2)) && ((mv2.v) == (1))));
    assert!((swapped_once_6()));
    object!(mp, (MovedPair), |mp| {
        Moved::constructor_1(&raw mut (*mp).x, 3);
        Moved::constructor_1(&raw mut (*mp).y, 4);
    });
    swap((&mut mp.x).bind_lvalue(), (&mut mp.y).bind_lvalue());
    assert!((((mp.x.v) == (4)) && ((mp.y.v) == (3))));
    assert!((swapped_once_6()));
    let mut marr: [Moved; 2] = ZeroInitialization::zero_init();
    {
        Moved::constructor_1(&raw mut (*&raw mut marr)[0], 5);
        Moved::constructor_1(&raw mut (*&raw mut marr)[1], 6);
    };
    let _dtor_marr = std::mem::DropGuard::new(&raw mut marr, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    swap(
        (&mut marr[(0) as usize]).bind_lvalue(),
        (&mut marr[(1) as usize]).bind_lvalue(),
    );
    assert!((((marr[(0) as usize].v) == (6)) && ((marr[(1) as usize].v) == (5))));
    assert!((swapped_once_6()));
    swap((&mut mv1).bind_lvalue(), (&mut mv1).bind_lvalue());
    assert!(((mv1.v) == (2)));
    assert!((swapped_once_6()));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut o1: Owner = Owner {
        p: Some(Box::new(1)),
    };
    let _dtor_o1 = std::mem::DropGuard::new(&raw mut o1, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut o2: Owner = Owner {
        p: Some(Box::new(2)),
    };
    let _dtor_o2 = std::mem::DropGuard::new(&raw mut o2, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    swap((&mut o1).bind_lvalue(), (&mut o2).bind_lvalue());
    assert!(
        ((((o1.p)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
            .bind_lvalue()
            .read())
            == (2))
            && (((o2.p)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
                .bind_lvalue()
                .read())
                == (1)))
    );
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
}
impl Constructor<()> for Tracked {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Tracked {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Tracked::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Pair::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for CopyOnly {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        CopyOnly::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Moved {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Moved::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Owner {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Owner::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const copy_only_copies_1);
    std::cell::LazyCell::force(&*&raw const copy_only_dtors_2);
    std::cell::LazyCell::force(&*&raw const moves_3);
    std::cell::LazyCell::force(&*&raw const move_assigns_4);
    std::cell::LazyCell::force(&*&raw const moved_dtors_5);
}
