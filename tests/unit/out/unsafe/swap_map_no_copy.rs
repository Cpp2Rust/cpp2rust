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
#[derive(CppRecord, Destructible, Swappable, Conversions)]
#[conversions(copy, move)]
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
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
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
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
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
    CppRecord, DefaultConstructible, MoveConstructible, MoveAssignable, Swappable, Conversions,
)]
#[conversions(copy)]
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
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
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
#[derive(CppRecord, DefaultConstructible, Swappable, Conversions)]
#[conversions(copy, move)]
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
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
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
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
pub struct Owner {
    pub p: Option<Box<i32>>,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Owner {
    fn default() -> Self {
        unsafe { Owner { p: None } }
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
    Swappable::swap(
        (&mut a).bind::<LvalueRef<Tracked>>(),
        (&mut b).bind::<LvalueRef<Tracked>>(),
    );
    assert!(((a.v) == (2)) && ((b.v) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut m1: UnsafeMap<i32, (i32, Tracked)> = UnsafeMap::new();
    {
        let mut __tmp_0: i32;
        ({
            let mut _o: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut _o, 10);
            assign!(
                (*{
                    __tmp_0 = 1;
                    &raw mut (*m1.subscript_move(
                        &mut __tmp_0,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default_constructed(),
                    ))
                }) = RvalueRef(_o)
            )
        })
    };
    {
        let mut __tmp_1: i32;
        ({
            let mut _o: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut _o, 20);
            assign!(
                (*{
                    __tmp_1 = 2;
                    &raw mut (*m1.subscript_move(
                        &mut __tmp_1,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default_constructed(),
                    ))
                }) = RvalueRef(_o)
            )
        })
    };
    let mut m2: UnsafeMap<i32, (i32, Tracked)> = UnsafeMap::new();
    {
        let mut __tmp_2: i32;
        ({
            let mut _o: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut _o, 30);
            assign!(
                (*{
                    __tmp_2 = 3;
                    &raw mut (*m2.subscript_move(
                        &mut __tmp_2,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default_constructed(),
                    ))
                }) = RvalueRef(_o)
            )
        })
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let mut __tmp_3: i32;
        let mut __tmp_4: i32;
        Swappable::swap(
            ({
                __tmp_3 = 1;
                &mut (*m1.subscript_move(
                    &mut __tmp_3,
                    |__k| cpp_move!(__k),
                    || <Tracked>::default_constructed(),
                ))
            })
            .bind::<LvalueRef<Tracked>>(),
            ({
                __tmp_4 = 2;
                &mut (*m1.subscript_move(
                    &mut __tmp_4,
                    |__k| cpp_move!(__k),
                    || <Tracked>::default_constructed(),
                ))
            })
            .bind::<LvalueRef<Tracked>>(),
        )
    };
    assert!(
        ({
            let mut __tmp_5: i32;
            (({
                __tmp_5 = 1;
                (*m1.subscript_move(
                    &mut __tmp_5,
                    |__k| cpp_move!(__k),
                    || <Tracked>::default_constructed(),
                ))
                .v
            }) == (20))
        }) && ({
            let mut __tmp_6: i32;
            (({
                __tmp_6 = 2;
                (*m1.subscript_move(
                    &mut __tmp_6,
                    |__k| cpp_move!(__k),
                    || <Tracked>::default_constructed(),
                ))
                .v
            }) == (10))
        })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    Swappable::swap(
        (&mut m1).bind::<LvalueRef<UnsafeMap<i32, (i32, Tracked)>>>(),
        (&mut m2).bind::<LvalueRef<UnsafeMap<i32, (i32, Tracked)>>>(),
    );
    assert!(
        ((m1.len()) == (1_usize))
            && ({
                let mut __tmp_7: i32;
                (({
                    __tmp_7 = 3;
                    (*m1.subscript_move(
                        &mut __tmp_7,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default_constructed(),
                    ))
                    .v
                }) == (30))
            })
    );
    assert!(
        (((m2.len()) == (2_usize))
            && ({
                let mut __tmp_8: i32;
                (({
                    __tmp_8 = 1;
                    (*m2.subscript_move(
                        &mut __tmp_8,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default_constructed(),
                    ))
                    .v
                }) == (20))
            }))
            && ({
                let mut __tmp_9: i32;
                (({
                    __tmp_9 = 2;
                    (*m2.subscript_move(
                        &mut __tmp_9,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default_constructed(),
                    ))
                    .v
                }) == (10))
            })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut arr: [Tracked; 3] = ZeroInitialization::zero_init();
    {
        Tracked::constructor_2(&raw mut (*&raw mut arr)[0], 1);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[1], 2);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[2], 3);
    };
    Swappable::swap(
        (&mut arr[(0) as usize]).bind::<LvalueRef<Tracked>>(),
        (&mut arr[(2) as usize]).bind::<LvalueRef<Tracked>>(),
    );
    assert!(((arr[(0) as usize].v) == (3)) && ((arr[(2) as usize].v) == (1)));
    Swappable::swap(
        (&mut arr[(1) as usize]).bind::<LvalueRef<Tracked>>(),
        (&mut arr[(1) as usize]).bind::<LvalueRef<Tracked>>(),
    );
    assert!(((arr[(1) as usize].v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut vec_: UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>> = {
        let mut __v: UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 4);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut vec_)
                .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 5);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut vec_)
                .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    Swappable::swap(
        (&mut *UnsafeCxxVector::element(
            (&mut vec_)
                .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
            0_usize,
        ))
            .bind::<LvalueRef<Tracked>>(),
        (&mut *UnsafeCxxVector::element(
            (&mut vec_)
                .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
            1_usize,
        ))
            .bind::<LvalueRef<Tracked>>(),
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut vec_)
                .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
            0_usize
        ))
        .v) == (5))
            && (((*UnsafeCxxVector::element(
                (&mut vec_)
                    .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
                1_usize
            ))
            .v) == (4))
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
        (&mut pairs[(0) as usize].x).bind::<LvalueRef<Tracked>>(),
        (&mut p.y).bind::<LvalueRef<Tracked>>(),
    );
    assert!(((pairs[(0) as usize].x.v) == (11)) && ((p.y.v) == (6)));
    Swappable::swap(
        (&mut pairs[(0) as usize]).bind::<LvalueRef<Pair>>(),
        (&mut pairs[(1) as usize]).bind::<LvalueRef<Pair>>(),
    );
    assert!(((pairs[(0) as usize].x.v) == (8)) && ((pairs[(1) as usize].x.v) == (11)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    Swappable::swap(
        (&mut p.x).bind::<LvalueRef<Tracked>>(),
        (&mut p.y).bind::<LvalueRef<Tracked>>(),
    );
    assert!(((p.x.v) == (6)) && ((p.y.v) == (10)));
    Swappable::swap(
        (&mut pairs[(0) as usize].x).bind::<LvalueRef<Tracked>>(),
        (&mut pairs[(1) as usize].y).bind::<LvalueRef<Tracked>>(),
    );
    assert!(((pairs[(0) as usize].x.v) == (7)) && ((pairs[(1) as usize].y.v) == (8)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut arrays: Arrays = <Arrays>::default();
    arrays.a[(0) as usize].v = 1;
    arrays.b[(1) as usize].v = 2;
    Swappable::swap(
        (&mut arrays.a[(0) as usize]).bind::<LvalueRef<Tracked>>(),
        (&mut arrays.b[(1) as usize]).bind::<LvalueRef<Tracked>>(),
    );
    assert!(((arrays.a[(0) as usize].v) == (2)) && ((arrays.b[(1) as usize].v) == (1)));
    Swappable::swap(
        (&mut arrays.a[(0) as usize]).bind::<LvalueRef<Tracked>>(),
        (&mut arrays.a[(1) as usize]).bind::<LvalueRef<Tracked>>(),
    );
    assert!(((arrays.a[(0) as usize].v) == (0)) && ((arrays.a[(1) as usize].v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut grid: UnsafeCxxVector<
        UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>,
    > = {
        let mut __v: UnsafeCxxVector<
            UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
            UnsafeCxxStdAllocator<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>,
        > = ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (2_usize,));
        __v
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 1);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut *UnsafeCxxVector::element(
                (&mut grid).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        UnsafeCxxStdAllocator<
                            UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        >,
                    >,
                >>(),
                0_usize,
            ))
                .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 2);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut *UnsafeCxxVector::element(
                (&mut grid).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        UnsafeCxxStdAllocator<
                            UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        >,
                    >,
                >>(),
                0_usize,
            ))
                .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Tracked = {
            let mut __v: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut __v, 3);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut *UnsafeCxxVector::element(
                (&mut grid).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        UnsafeCxxStdAllocator<
                            UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        >,
                    >,
                >>(),
                1_usize,
            ))
                .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    Swappable::swap(
        (&mut *UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element(
                (&mut grid).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        UnsafeCxxStdAllocator<
                            UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        >,
                    >,
                >>(),
                0_usize,
            ))
                .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
            1_usize,
        ))
            .bind::<LvalueRef<Tracked>>(),
        (&mut *UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element(
                (&mut grid).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        UnsafeCxxStdAllocator<
                            UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        >,
                    >,
                >>(),
                1_usize,
            ))
                .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
            0_usize,
        ))
            .bind::<LvalueRef<Tracked>>(),
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element(
                (&mut grid).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        UnsafeCxxStdAllocator<
                            UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        >,
                    >,
                >>(),
                0_usize
            ))
                .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
            1_usize
        ))
        .v) == (3))
            && (((*UnsafeCxxVector::element(
                (&mut *UnsafeCxxVector::element(
                    (&mut grid).bind::<LvalueRef<
                        UnsafeCxxVector<
                            UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                            UnsafeCxxStdAllocator<
                                UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                            >,
                        >,
                    >>(),
                    1_usize
                ))
                    .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
                0_usize
            ))
            .v) == (2))
    );
    Swappable::swap(
        (&mut *UnsafeCxxVector::element(
            (&mut grid).bind::<LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>,
                >,
            >>(),
            0_usize,
        ))
            .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
        (&mut *UnsafeCxxVector::element(
            (&mut grid).bind::<LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>,
                >,
            >>(),
            1_usize,
        ))
            .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut *UnsafeCxxVector::element(
                (&mut grid).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        UnsafeCxxStdAllocator<
                            UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                        >,
                    >,
                >>(),
                0_usize
            ))
                .bind::<LvalueRef<Const<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>>(
                )
        )) == (1_usize))
            && (((*UnsafeCxxVector::element(
                (&mut *UnsafeCxxVector::element(
                    (&mut grid).bind::<LvalueRef<
                        UnsafeCxxVector<
                            UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                            UnsafeCxxStdAllocator<
                                UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>,
                            >,
                        >,
                    >>(),
                    0_usize
                ))
                    .bind::<LvalueRef<UnsafeCxxVector<Tracked, UnsafeCxxStdAllocator<Tracked>>>>(),
                0_usize
            ))
            .v) == (2))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut maps: [UnsafeMap<i32, (i32, Tracked)>; 2] =
        std::array::from_fn::<_, 2, _>(|_| UnsafeMap::new());
    {
        let mut __tmp_10: i32;
        ({
            let mut _o: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut _o, 1);
            assign!(
                (*{
                    __tmp_10 = 1;
                    &raw mut (*maps[(0) as usize].subscript_move(
                        &mut __tmp_10,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default_constructed(),
                    ))
                }) = RvalueRef(_o)
            )
        })
    };
    {
        let mut __tmp_11: i32;
        ({
            let mut _o: Tracked = ZeroInitialization::zero_init();
            Tracked::constructor_2(&raw mut _o, 2);
            assign!(
                (*{
                    __tmp_11 = 2;
                    &raw mut (*maps[(1) as usize].subscript_move(
                        &mut __tmp_11,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default_constructed(),
                    ))
                }) = RvalueRef(_o)
            )
        })
    };
    Swappable::swap(
        (&mut maps[(0) as usize]).bind::<LvalueRef<UnsafeMap<i32, (i32, Tracked)>>>(),
        (&mut maps[(1) as usize]).bind::<LvalueRef<UnsafeMap<i32, (i32, Tracked)>>>(),
    );
    assert!(
        ((maps[(0) as usize].len()) == (1_usize))
            && ({
                let mut __tmp_12: i32;
                (({
                    __tmp_12 = 2;
                    (*maps[(0) as usize].subscript_move(
                        &mut __tmp_12,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default_constructed(),
                    ))
                    .v
                }) == (2))
            })
    );
    assert!(
        ((maps[(1) as usize].len()) == (1_usize))
            && ({
                let mut __tmp_13: i32;
                (({
                    __tmp_13 = 1;
                    (*maps[(1) as usize].subscript_move(
                        &mut __tmp_13,
                        |__k| cpp_move!(__k),
                        || <Tracked>::default_constructed(),
                    ))
                    .v
                }) == (1))
            })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    object!(c1, CopyOnly::constructor_1(1));
    object!(c2, CopyOnly::constructor_1(2));
    Swappable::swap(
        (&mut c1).bind::<LvalueRef<CopyOnly>>(),
        (&mut c2).bind::<LvalueRef<CopyOnly>>(),
    );
    assert!(((c1.v) == (2)) && ((c2.v) == (1)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (1))
    );
    object!(cp, CopyOnlyPair, |cp| {
        CopyOnly::constructor_1(&raw mut (*cp).x, 3);
        CopyOnly::constructor_1(&raw mut (*cp).y, 4);
    });
    Swappable::swap(
        (&mut cp.x).bind::<LvalueRef<CopyOnly>>(),
        (&mut cp.y).bind::<LvalueRef<CopyOnly>>(),
    );
    assert!(((cp.x.v) == (4)) && ((cp.y.v) == (3)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (6))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (2))
    );
    let mut carr: [CopyOnly; 2] = ZeroInitialization::zero_init();
    {
        CopyOnly::constructor_1(&raw mut (*&raw mut carr)[0], 5);
        CopyOnly::constructor_1(&raw mut (*&raw mut carr)[1], 6);
    };
    Swappable::swap(
        (&mut carr[(0) as usize]).bind::<LvalueRef<CopyOnly>>(),
        (&mut carr[(1) as usize]).bind::<LvalueRef<CopyOnly>>(),
    );
    assert!(((carr[(0) as usize].v) == (6)) && ((carr[(1) as usize].v) == (5)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (9))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (3))
    );
    object!(mv1, Moved::constructor_1(1));
    object!(mv2, Moved::constructor_1(2));
    Swappable::swap(
        (&mut mv1).bind::<LvalueRef<Moved>>(),
        (&mut mv2).bind::<LvalueRef<Moved>>(),
    );
    assert!(((mv1.v) == (2)) && ((mv2.v) == (1)));
    assert!(swapped_once_6());
    object!(mp, MovedPair, |mp| {
        Moved::constructor_1(&raw mut (*mp).x, 3);
        Moved::constructor_1(&raw mut (*mp).y, 4);
    });
    Swappable::swap(
        (&mut mp.x).bind::<LvalueRef<Moved>>(),
        (&mut mp.y).bind::<LvalueRef<Moved>>(),
    );
    assert!(((mp.x.v) == (4)) && ((mp.y.v) == (3)));
    assert!(swapped_once_6());
    let mut marr: [Moved; 2] = ZeroInitialization::zero_init();
    {
        Moved::constructor_1(&raw mut (*&raw mut marr)[0], 5);
        Moved::constructor_1(&raw mut (*&raw mut marr)[1], 6);
    };
    Swappable::swap(
        (&mut marr[(0) as usize]).bind::<LvalueRef<Moved>>(),
        (&mut marr[(1) as usize]).bind::<LvalueRef<Moved>>(),
    );
    assert!(((marr[(0) as usize].v) == (6)) && ((marr[(1) as usize].v) == (5)));
    assert!(swapped_once_6());
    Swappable::swap(
        (&mut mv1).bind::<LvalueRef<Moved>>(),
        (&mut mv1).bind::<LvalueRef<Moved>>(),
    );
    assert!(((mv1.v) == (2)));
    assert!(swapped_once_6());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut o1: Owner = Owner {
        p: Some(Box::new(1)),
    };
    let mut o2: Owner = Owner {
        p: Some(Box::new(2)),
    };
    Swappable::swap(
        (&mut o1).bind::<LvalueRef<Owner>>(),
        (&mut o2).bind::<LvalueRef<Owner>>(),
    );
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
