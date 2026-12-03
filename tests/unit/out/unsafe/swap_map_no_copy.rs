extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe)]
pub struct Tracked {
    pub v: i32,
}
impl ConstructibleFromUnsafe<()> for Tracked {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).v).write(0);
    }
}
impl ConstructibleFromUnsafe<(i32,)> for Tracked {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<Tracked> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Tracked {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Tracked> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Tracked {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Tracked> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Tracked {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<Tracked>>,)) {
        let o = (o.as_ptr() as *const Tracked);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Tracked {}
impl ConvertibleToUnsafe<Tracked> for LvalueRefUnsafe<Const<Tracked>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Tracked {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<Tracked>,)) {
        let o = (o.as_ptr() as *mut Tracked);
        (&raw mut (*this).v).write((*o).v);
    }
}
impl MoveConstructibleUnsafe for Tracked {}
impl ConvertibleToUnsafe<Tracked> for RvalueRefUnsafe<Tracked> {}
impl CopyAssignableUnsafe for Tracked {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRefUnsafe<Const<Tracked>>) -> *mut Tracked {
        let o = (o.as_ptr() as *const Tracked);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
        return &mut (*this);
    }
}
impl MoveAssignableUnsafe for Tracked {
    unsafe fn move_assign(this: *mut Self, o: RvalueRefUnsafe<Tracked>) -> *mut Tracked {
        let o = (o.as_ptr() as *mut Tracked);
        (*this).v = (*o).v;
        return &mut (*this);
    }
}
impl Default for Tracked {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Tracked = <Tracked>::zero_init();
                <Tracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct Pair {
    pub x: Tracked,
    pub y: Tracked,
}
impl ConstructibleFromUnsafe<()> for Pair {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <Tracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut (*this).x, ());
        <Tracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut (*this).y, ());
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct Arrays {
    pub a: [Tracked; 2],
    pub b: [Tracked; 2],
}
impl ConstructibleFromUnsafe<()> for Arrays {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).a).write(std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
            __v
        }));
        (&raw mut (*this).b).write(std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
            __v
        }));
    }
}
pub static mut copy_only_copies_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copy_only_dtors_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct CopyOnly {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for CopyOnly {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<CopyOnly> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for CopyOnly {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <CopyOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<CopyOnly> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for CopyOnly {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <CopyOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<CopyOnly> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CopyOnly {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<CopyOnly>>,)) {
        let o = (o.as_ptr() as *const CopyOnly);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for CopyOnly {}
impl ConvertibleToUnsafe<CopyOnly> for LvalueRefUnsafe<Const<CopyOnly>> {}
impl DestructibleUnsafe for CopyOnly {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for CopyOnly {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRefUnsafe<Const<CopyOnly>>) -> *mut CopyOnly {
        let o = (o.as_ptr() as *const CopyOnly);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)).prefix_inc();
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct CopyOnlyPair {
    #[destroy]
    pub x: CopyOnly,
    #[destroy]
    pub y: CopyOnly,
}
pub static mut moves_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut move_assigns_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moved_dtors_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, SwappableUnsafe)]
pub struct Moved {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Moved {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<Moved> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Moved {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Moved as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Moved> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Moved {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Moved as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Moved> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Moved {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<Moved>>,)) {
        let o = (o.as_ptr() as *const Moved);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Moved {}
impl ConvertibleToUnsafe<Moved> for LvalueRefUnsafe<Const<Moved>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Moved {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<Moved>,)) {
        let o = (o.as_ptr() as *mut Moved);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)).prefix_inc();
    }
}
impl MoveConstructibleUnsafe for Moved {}
impl ConvertibleToUnsafe<Moved> for RvalueRefUnsafe<Moved> {}
impl CopyAssignableUnsafe for Moved {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRefUnsafe<Const<Moved>>) -> *mut Moved {
        let o = (o.as_ptr() as *const Moved);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
        return &mut (*this);
    }
}
impl MoveAssignableUnsafe for Moved {
    unsafe fn move_assign(this: *mut Self, o: RvalueRefUnsafe<Moved>) -> *mut Moved {
        let o = (o.as_ptr() as *mut Moved);
        (*this).v = (*o).v;
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_4)).prefix_inc();
        return &mut (*this);
    }
}
impl DestructibleUnsafe for Moved {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moved_dtors_5)).prefix_inc();
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct MovedPair {
    #[destroy]
    pub x: Moved,
    #[destroy]
    pub y: Moved,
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
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
pub struct Owner {
    pub p: Option<Box<i32>>,
}
impl ConstructibleFromUnsafe<()> for Owner {
    unsafe fn constructor(this: *mut Self, _: ()) {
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
    object_unsafe!(a, Tracked, (i32,), (1,));
    object_unsafe!(b, Tracked, (i32,), (2,));
    {
        let __a: *mut _ = &mut a;
        let __b: *mut _ = &mut b;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((a.v) == (2)) && ((b.v) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut m1: UnsafeMap<i32, (i32, Tracked)> = UnsafeMap::new();
    {
        let mut __tmp_0: i32;
        (unsafe {
            let mut _o: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _o, (10,));
            assign_unsafe!(
                (*{
                    __tmp_0 = 1;
                    &raw mut (*m1.subscript_move(
                        &mut __tmp_0,
                        |__k| cpp_move_unsafe!(__k),
                        || <Tracked>::default(),
                    ))
                }) = RvalueRefUnsafe(_o)
            )
        })
    };
    {
        let mut __tmp_1: i32;
        (unsafe {
            let mut _o: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _o, (20,));
            assign_unsafe!(
                (*{
                    __tmp_1 = 2;
                    &raw mut (*m1.subscript_move(
                        &mut __tmp_1,
                        |__k| cpp_move_unsafe!(__k),
                        || <Tracked>::default(),
                    ))
                }) = RvalueRefUnsafe(_o)
            )
        })
    };
    let mut m2: UnsafeMap<i32, (i32, Tracked)> = UnsafeMap::new();
    {
        let mut __tmp_2: i32;
        (unsafe {
            let mut _o: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _o, (30,));
            assign_unsafe!(
                (*{
                    __tmp_2 = 3;
                    &raw mut (*m2.subscript_move(
                        &mut __tmp_2,
                        |__k| cpp_move_unsafe!(__k),
                        || <Tracked>::default(),
                    ))
                }) = RvalueRefUnsafe(_o)
            )
        })
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let mut __tmp_3: i32;
        let mut __tmp_4: i32;
        {
            let __a: *mut _ = {
                __tmp_3 = 1;
                &mut (*m1.subscript_move(
                    &mut __tmp_3,
                    |__k| cpp_move_unsafe!(__k),
                    || <Tracked>::default(),
                ))
            };
            let __b: *mut _ = {
                __tmp_4 = 2;
                &mut (*m1.subscript_move(
                    &mut __tmp_4,
                    |__k| cpp_move_unsafe!(__k),
                    || <Tracked>::default(),
                ))
            };
            SwappableUnsafe::swap(&mut *__a, __b)
        }
    };
    assert!(
        ({
            let mut __tmp_5: i32;
            (({
                __tmp_5 = 1;
                (*m1.subscript_move(
                    &mut __tmp_5,
                    |__k| cpp_move_unsafe!(__k),
                    || <Tracked>::default(),
                ))
                .v
            }) == (20))
        }) && ({
            let mut __tmp_6: i32;
            (({
                __tmp_6 = 2;
                (*m1.subscript_move(
                    &mut __tmp_6,
                    |__k| cpp_move_unsafe!(__k),
                    || <Tracked>::default(),
                ))
                .v
            }) == (10))
        })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let __a: *mut _ = &mut m1;
        let __b: *mut _ = &mut m2;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(
        ((m1.len()) == (1_usize))
            && ({
                let mut __tmp_7: i32;
                (({
                    __tmp_7 = 3;
                    (*m1.subscript_move(
                        &mut __tmp_7,
                        |__k| cpp_move_unsafe!(__k),
                        || <Tracked>::default(),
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
                        |__k| cpp_move_unsafe!(__k),
                        || <Tracked>::default(),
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
                        |__k| cpp_move_unsafe!(__k),
                        || <Tracked>::default(),
                    ))
                    .v
                }) == (10))
            })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut arr: [Tracked; 3] = [
        {
            let mut __v: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (1,));
            __v
        },
        {
            let mut __v: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (2,));
            __v
        },
        {
            let mut __v: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (3,));
            __v
        },
    ];
    {
        let __a: *mut _ = &mut arr[(0) as usize];
        let __b: *mut _ = &mut arr[(2) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((arr[(0) as usize].v) == (3)) && ((arr[(2) as usize].v) == (1)));
    {
        let __a: *mut _ = &mut arr[(1) as usize];
        let __b: *mut _ = &mut arr[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((arr[(1) as usize].v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut vec_: Vec<Tracked> = Vec::new();
    vec_.push_mut({
        let mut __v: Tracked = <Tracked>::zero_init();
        <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (4,));
        __v
    });
    vec_.push_mut({
        let mut __v: Tracked = <Tracked>::zero_init();
        <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (5,));
        __v
    });
    {
        let __a: *mut _ = &mut vec_[(0_usize)];
        let __b: *mut _ = &mut vec_[(1_usize)];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((vec_[(0_usize)].v) == (5)) && ((vec_[(1_usize)].v) == (4)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut pairs: [Pair; 2] = [
        Pair {
            x: {
                let mut __v: Tracked = <Tracked>::zero_init();
                <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (6,));
                __v
            },
            y: {
                let mut __v: Tracked = <Tracked>::zero_init();
                <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (7,));
                __v
            },
        },
        Pair {
            x: {
                let mut __v: Tracked = <Tracked>::zero_init();
                <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (8,));
                __v
            },
            y: {
                let mut __v: Tracked = <Tracked>::zero_init();
                <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (9,));
                __v
            },
        },
    ];
    let mut p: Pair = Pair {
        x: {
            let mut __v: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (10,));
            __v
        },
        y: {
            let mut __v: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (11,));
            __v
        },
    };
    {
        let __a: *mut _ = &mut pairs[(0) as usize].x;
        let __b: *mut _ = &mut p.y;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((pairs[(0) as usize].x.v) == (11)) && ((p.y.v) == (6)));
    {
        let __a: *mut _ = &mut pairs[(0) as usize];
        let __b: *mut _ = &mut pairs[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((pairs[(0) as usize].x.v) == (8)) && ((pairs[(1) as usize].x.v) == (11)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let __a: *mut _ = &mut p.x;
        let __b: *mut _ = &mut p.y;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((p.x.v) == (6)) && ((p.y.v) == (10)));
    {
        let __a: *mut _ = &mut pairs[(0) as usize].x;
        let __b: *mut _ = &mut pairs[(1) as usize].y;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((pairs[(0) as usize].x.v) == (7)) && ((pairs[(1) as usize].y.v) == (8)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    object_unsafe!(arrays, Arrays);
    arrays.a[(0) as usize].v = 1;
    arrays.b[(1) as usize].v = 2;
    {
        let __a: *mut _ = &mut arrays.a[(0) as usize];
        let __b: *mut _ = &mut arrays.b[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((arrays.a[(0) as usize].v) == (2)) && ((arrays.b[(1) as usize].v) == (1)));
    {
        let __a: *mut _ = &mut arrays.a[(0) as usize];
        let __b: *mut _ = &mut arrays.a[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((arrays.a[(0) as usize].v) == (0)) && ((arrays.a[(1) as usize].v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut grid: Vec<Vec<Tracked>> = Vec::from_fn(2_usize, |_| Default::default());
    grid[(0_usize)].push_mut({
        let mut __v: Tracked = <Tracked>::zero_init();
        <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (1,));
        __v
    });
    grid[(0_usize)].push_mut({
        let mut __v: Tracked = <Tracked>::zero_init();
        <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (2,));
        __v
    });
    grid[(1_usize)].push_mut({
        let mut __v: Tracked = <Tracked>::zero_init();
        <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (3,));
        __v
    });
    {
        let __a: *mut _ = &mut grid[(0_usize)][(1_usize)];
        let __b: *mut _ = &mut grid[(1_usize)][(0_usize)];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((grid[(0_usize)][(1_usize)].v) == (3)) && ((grid[(1_usize)][(0_usize)].v) == (2)));
    {
        let __a: *mut _ = &mut grid[(0_usize)];
        let __b: *mut _ = &mut grid[(1_usize)];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((grid[(0_usize)].len()) == (1_usize)) && ((grid[(0_usize)][(0_usize)].v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut maps: [UnsafeMap<i32, (i32, Tracked)>; 2] =
        std::array::from_fn::<_, 2, _>(|_| UnsafeMap::new());
    {
        let mut __tmp_10: i32;
        (unsafe {
            let mut _o: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _o, (1,));
            assign_unsafe!(
                (*{
                    __tmp_10 = 1;
                    &raw mut (*maps[(0) as usize].subscript_move(
                        &mut __tmp_10,
                        |__k| cpp_move_unsafe!(__k),
                        || <Tracked>::default(),
                    ))
                }) = RvalueRefUnsafe(_o)
            )
        })
    };
    {
        let mut __tmp_11: i32;
        (unsafe {
            let mut _o: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _o, (2,));
            assign_unsafe!(
                (*{
                    __tmp_11 = 2;
                    &raw mut (*maps[(1) as usize].subscript_move(
                        &mut __tmp_11,
                        |__k| cpp_move_unsafe!(__k),
                        || <Tracked>::default(),
                    ))
                }) = RvalueRefUnsafe(_o)
            )
        })
    };
    {
        let __a: *mut _ = &mut maps[(0) as usize];
        let __b: *mut _ = &mut maps[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(
        ((maps[(0) as usize].len()) == (1_usize))
            && ({
                let mut __tmp_12: i32;
                (({
                    __tmp_12 = 2;
                    (*maps[(0) as usize].subscript_move(
                        &mut __tmp_12,
                        |__k| cpp_move_unsafe!(__k),
                        || <Tracked>::default(),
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
                        |__k| cpp_move_unsafe!(__k),
                        || <Tracked>::default(),
                    ))
                    .v
                }) == (1))
            })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    object_unsafe!(c1, CopyOnly, (i32,), (1,));
    object_unsafe!(c2, CopyOnly, (i32,), (2,));
    {
        let __a: *mut _ = &mut c1;
        let __b: *mut _ = &mut c2;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((c1.v) == (2)) && ((c2.v) == (1)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (1))
    );
    let mut cp: CopyOnlyPair = CopyOnlyPair {
        x: {
            let mut __v: CopyOnly = <CopyOnly>::zero_init();
            <CopyOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (3,));
            __v
        },
        y: {
            let mut __v: CopyOnly = <CopyOnly>::zero_init();
            <CopyOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (4,));
            __v
        },
    };
    let _dtor_cp = std::mem::DropGuard::new(&raw mut cp, |__p| unsafe {
        DestructibleUnsafe::destroy(__p)
    });
    {
        let __a: *mut _ = &mut cp.x;
        let __b: *mut _ = &mut cp.y;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((cp.x.v) == (4)) && ((cp.y.v) == (3)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (6))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (2))
    );
    let mut carr: [CopyOnly; 2] = [
        {
            let mut __v: CopyOnly = <CopyOnly>::zero_init();
            <CopyOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (5,));
            __v
        },
        {
            let mut __v: CopyOnly = <CopyOnly>::zero_init();
            <CopyOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (6,));
            __v
        },
    ];
    {
        let __a: *mut _ = &mut carr[(0) as usize];
        let __b: *mut _ = &mut carr[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((carr[(0) as usize].v) == (6)) && ((carr[(1) as usize].v) == (5)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (9))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (3))
    );
    object_unsafe!(mv1, Moved, (i32,), (1,));
    object_unsafe!(mv2, Moved, (i32,), (2,));
    {
        let __a: *mut _ = &mut mv1;
        let __b: *mut _ = &mut mv2;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((mv1.v) == (2)) && ((mv2.v) == (1)));
    assert!((unsafe { swapped_once_6() }));
    let mut mp: MovedPair = MovedPair {
        x: {
            let mut __v: Moved = <Moved>::zero_init();
            <Moved as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (3,));
            __v
        },
        y: {
            let mut __v: Moved = <Moved>::zero_init();
            <Moved as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (4,));
            __v
        },
    };
    let _dtor_mp = std::mem::DropGuard::new(&raw mut mp, |__p| unsafe {
        DestructibleUnsafe::destroy(__p)
    });
    {
        let __a: *mut _ = &mut mp.x;
        let __b: *mut _ = &mut mp.y;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((mp.x.v) == (4)) && ((mp.y.v) == (3)));
    assert!((unsafe { swapped_once_6() }));
    let mut marr: [Moved; 2] = [
        {
            let mut __v: Moved = <Moved>::zero_init();
            <Moved as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (5,));
            __v
        },
        {
            let mut __v: Moved = <Moved>::zero_init();
            <Moved as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (6,));
            __v
        },
    ];
    {
        let __a: *mut _ = &mut marr[(0) as usize];
        let __b: *mut _ = &mut marr[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((marr[(0) as usize].v) == (6)) && ((marr[(1) as usize].v) == (5)));
    assert!((unsafe { swapped_once_6() }));
    {
        let __a: *mut _ = &mut mv1;
        let __b: *mut _ = &mut mv1;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((mv1.v) == (2)));
    assert!((unsafe { swapped_once_6() }));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut o1: Owner = Owner {
        p: Some(Box::new(1)),
    };
    let mut o2: Owner = Owner {
        p: Some(Box::new(2)),
    };
    {
        let __a: *mut _ = &mut o1;
        let __b: *mut _ = &mut o2;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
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
