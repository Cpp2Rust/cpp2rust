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
#[derive(
    VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DestructibleUnsafe, SwappableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
pub struct Tracked {
    pub v: i32,
}
impl Tracked {
    pub unsafe fn construct_2(&mut self) {
        (&raw mut self.v).write(0);
    }
    pub unsafe fn construct_1(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl CopyConstructibleUnsafe for Tracked {
    unsafe fn copy_constructor(&mut self, o: *const Tracked) {
        (&raw mut self.v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl MoveConstructibleUnsafe for Tracked {
    unsafe fn move_constructor(&mut self, o: *mut Tracked) {
        (&raw mut self.v).write((*o).v);
    }
}
impl CopyAssignableUnsafe for Tracked {
    unsafe fn copy_assign(&mut self, o: *const Tracked) -> *mut Tracked {
        self.v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
        return &mut (*(self as *mut Tracked));
    }
}
impl MoveAssignableUnsafe for Tracked {
    unsafe fn move_assign(&mut self, o: *mut Tracked) -> *mut Tracked {
        self.v = (*o).v;
        return &mut (*(self as *mut Tracked));
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Tracked = <Tracked>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Tracked);
            __v
        }
    }
}
impl Default for Tracked {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Tracked = <Tracked>::zero_init();
                Tracked::construct_2(&mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct Pair {
    pub x: Tracked,
    pub y: Tracked,
}
impl MoveConstructibleUnsafe for Pair {
    unsafe fn move_constructor(&mut self, _a0: *mut Pair) {
        (&raw mut self.x).write({
            let mut __v: Tracked = <Tracked>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*_a0).x });
            __v
        });
        (&raw mut self.y).write({
            let mut __v: Tracked = <Tracked>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*_a0).y });
            __v
        });
    }
}
impl CopyAssignableUnsafe for Pair {
    unsafe fn copy_assign(&mut self, _a0: *const Pair) -> *mut Pair {
        (unsafe {
            let _o: *const Tracked = &(*_a0).x;
            CopyAssignableUnsafe::copy_assign(&mut self.x, _o)
        });
        (unsafe {
            let _o: *const Tracked = &(*_a0).y;
            CopyAssignableUnsafe::copy_assign(&mut self.y, _o)
        });
        return &mut (*(self as *mut Pair));
    }
}
impl MoveAssignableUnsafe for Pair {
    unsafe fn move_assign(&mut self, _a0: *mut Pair) -> *mut Pair {
        (unsafe {
            let _o: *mut Tracked = &mut (*_a0).x;
            MoveAssignableUnsafe::move_assign(&mut self.x, _o)
        });
        (unsafe {
            let _o: *mut Tracked = &mut (*_a0).y;
            MoveAssignableUnsafe::move_assign(&mut self.y, _o)
        });
        return &mut (*(self as *mut Pair));
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct Arrays {
    pub a: [Tracked; 2],
    pub b: [Tracked; 2],
}
impl MoveConstructibleUnsafe for Arrays {
    unsafe fn move_constructor(&mut self, _a0: *mut Arrays) {
        (&raw mut self.a).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            let mut __v: Tracked = <Tracked>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*_a0).a[(__i)] });
            __v
        }));
        (&raw mut self.b).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            let mut __v: Tracked = <Tracked>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*_a0).b[(__i)] });
            __v
        }));
    }
}
impl CopyAssignableUnsafe for Arrays {
    unsafe fn copy_assign(&mut self, _a0: *const Arrays) -> *mut Arrays {
        {
            let mut __i0: usize = 0_usize;
            'loop_: while ((__i0) != (2_usize)) {
                'for_body: {
                    (unsafe {
                        let _o: *const Tracked = &(*_a0).a[(__i0)];
                        CopyAssignableUnsafe::copy_assign(&mut self.a[(__i0)], _o)
                    });
                }
                __i0.prefix_inc();
            }
        }
        {
            let mut __i0: usize = 0_usize;
            'loop_: while ((__i0) != (2_usize)) {
                'for_body: {
                    (unsafe {
                        let _o: *const Tracked = &(*_a0).b[(__i0)];
                        CopyAssignableUnsafe::copy_assign(&mut self.b[(__i0)], _o)
                    });
                }
                __i0.prefix_inc();
            }
        }
        return &mut (*(self as *mut Arrays));
    }
}
impl MoveAssignableUnsafe for Arrays {
    unsafe fn move_assign(&mut self, _a0: *mut Arrays) -> *mut Arrays {
        {
            let mut __i0: usize = 0_usize;
            'loop_: while ((__i0) != (2_usize)) {
                'for_body: {
                    (unsafe {
                        let _o: *mut Tracked = &mut (*_a0).a[(__i0)];
                        MoveAssignableUnsafe::move_assign(&mut self.a[(__i0)], _o)
                    });
                }
                __i0.prefix_inc();
            }
        }
        {
            let mut __i0: usize = 0_usize;
            'loop_: while ((__i0) != (2_usize)) {
                'for_body: {
                    (unsafe {
                        let _o: *mut Tracked = &mut (*_a0).b[(__i0)];
                        MoveAssignableUnsafe::move_assign(&mut self.b[(__i0)], _o)
                    });
                }
                __i0.prefix_inc();
            }
        }
        return &mut (*(self as *mut Arrays));
    }
}
pub static mut copy_only_copies_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copy_only_dtors_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct CopyOnly {
    pub v: i32,
}
impl CopyOnly {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl CopyConstructibleUnsafe for CopyOnly {
    unsafe fn copy_constructor(&mut self, o: *const CopyOnly) {
        (&raw mut self.v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)).prefix_inc();
    }
}
impl DestructibleUnsafe for CopyOnly {
    unsafe fn destroy(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for CopyOnly {
    unsafe fn copy_assign(&mut self, o: *const CopyOnly) -> *mut CopyOnly {
        self.v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)).prefix_inc();
        return &mut (*(self as *mut CopyOnly));
    }
}
impl Clone for CopyOnly {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: CopyOnly = <CopyOnly>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const CopyOnly);
            __v
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct CopyOnlyPair {
    pub x: CopyOnly,
    pub y: CopyOnly,
}
impl CopyAssignableUnsafe for CopyOnlyPair {
    unsafe fn copy_assign(&mut self, _a0: *const CopyOnlyPair) -> *mut CopyOnlyPair {
        (unsafe {
            let _o: *const CopyOnly = &(*_a0).x;
            CopyAssignableUnsafe::copy_assign(&mut self.x, _o)
        });
        (unsafe {
            let _o: *const CopyOnly = &(*_a0).y;
            CopyAssignableUnsafe::copy_assign(&mut self.y, _o)
        });
        return &mut (*(self as *mut CopyOnlyPair));
    }
}
impl DestructibleUnsafe for CopyOnlyPair {
    unsafe fn destroy(&mut self) {
        DestructibleUnsafe::destroy(&mut self.y);
        DestructibleUnsafe::destroy(&mut self.x);
    }
}
pub static mut moves_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut move_assigns_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moved_dtors_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, SwappableUnsafe, Default)]
#[cpp_from(i32, construct, value)]
pub struct Moved {
    pub v: i32,
}
impl Moved {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl CopyConstructibleUnsafe for Moved {
    unsafe fn copy_constructor(&mut self, o: *const Moved) {
        (&raw mut self.v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl MoveConstructibleUnsafe for Moved {
    unsafe fn move_constructor(&mut self, o: *mut Moved) {
        (&raw mut self.v).write((*o).v);
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for Moved {
    unsafe fn copy_assign(&mut self, o: *const Moved) -> *mut Moved {
        self.v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
        return &mut (*(self as *mut Moved));
    }
}
impl MoveAssignableUnsafe for Moved {
    unsafe fn move_assign(&mut self, o: *mut Moved) -> *mut Moved {
        self.v = (*o).v;
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_4)).prefix_inc();
        return &mut (*(self as *mut Moved));
    }
}
impl DestructibleUnsafe for Moved {
    unsafe fn destroy(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moved_dtors_5)).prefix_inc();
    }
}
impl Clone for Moved {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Moved = <Moved>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Moved);
            __v
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct MovedPair {
    pub x: Moved,
    pub y: Moved,
}
impl MoveConstructibleUnsafe for MovedPair {
    unsafe fn move_constructor(&mut self, _a0: *mut MovedPair) {
        (&raw mut self.x).write({
            let mut __v: Moved = <Moved>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*_a0).x });
            __v
        });
        (&raw mut self.y).write({
            let mut __v: Moved = <Moved>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*_a0).y });
            __v
        });
    }
}
impl CopyAssignableUnsafe for MovedPair {
    unsafe fn copy_assign(&mut self, _a0: *const MovedPair) -> *mut MovedPair {
        (unsafe {
            let _o: *const Moved = &(*_a0).x;
            CopyAssignableUnsafe::copy_assign(&mut self.x, _o)
        });
        (unsafe {
            let _o: *const Moved = &(*_a0).y;
            CopyAssignableUnsafe::copy_assign(&mut self.y, _o)
        });
        return &mut (*(self as *mut MovedPair));
    }
}
impl MoveAssignableUnsafe for MovedPair {
    unsafe fn move_assign(&mut self, _a0: *mut MovedPair) -> *mut MovedPair {
        (unsafe {
            let _o: *mut Moved = &mut (*_a0).x;
            MoveAssignableUnsafe::move_assign(&mut self.x, _o)
        });
        (unsafe {
            let _o: *mut Moved = &mut (*_a0).y;
            MoveAssignableUnsafe::move_assign(&mut self.y, _o)
        });
        return &mut (*(self as *mut MovedPair));
    }
}
impl DestructibleUnsafe for MovedPair {
    unsafe fn destroy(&mut self) {
        DestructibleUnsafe::destroy(&mut self.y);
        DestructibleUnsafe::destroy(&mut self.x);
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
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe, Default)]
pub struct Owner {
    pub p: Option<Box<i32>>,
}
impl MoveConstructibleUnsafe for Owner {
    unsafe fn move_constructor(&mut self, _a0: *mut Owner) {
        (&raw mut self.p).write((*_a0).p.take());
    }
}
impl MoveAssignableUnsafe for Owner {
    unsafe fn move_assign(&mut self, _a0: *mut Owner) -> *mut Owner {
        {
            self.p = (*_a0).p.take();
        };
        return &mut (*(self as *mut Owner));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Tracked = {
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct_1(&mut __v, { 1 });
        __v
    };
    let mut b: Tracked = {
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct_1(&mut __v, { 2 });
        __v
    };
    {
        let __a: *mut Tracked = &mut a;
        let __b: *mut Tracked = &mut b;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((a.v) == (2)) && ((b.v) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut m1: UnsafeMap<i32, (i32, Tracked)> = UnsafeMap::new();
    (unsafe {
        let mut _o: Tracked = {
            let mut __v: Tracked = <Tracked>::zero_init();
            Tracked::construct_1(&mut __v, { 10 });
            __v
        };
        MoveAssignableUnsafe::move_assign(
            &mut (*m1.subscript_move(&mut 1, |__k| cpp_move_unsafe!(__k), || <Tracked>::default())),
            &mut _o,
        )
    });
    (unsafe {
        let mut _o: Tracked = {
            let mut __v: Tracked = <Tracked>::zero_init();
            Tracked::construct_1(&mut __v, { 20 });
            __v
        };
        MoveAssignableUnsafe::move_assign(
            &mut (*m1.subscript_move(&mut 2, |__k| cpp_move_unsafe!(__k), || <Tracked>::default())),
            &mut _o,
        )
    });
    let mut m2: UnsafeMap<i32, (i32, Tracked)> = UnsafeMap::new();
    (unsafe {
        let mut _o: Tracked = {
            let mut __v: Tracked = <Tracked>::zero_init();
            Tracked::construct_1(&mut __v, { 30 });
            __v
        };
        MoveAssignableUnsafe::move_assign(
            &mut (*m2.subscript_move(&mut 3, |__k| cpp_move_unsafe!(__k), || <Tracked>::default())),
            &mut _o,
        )
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let __a: *mut Tracked =
            &mut (*m1.subscript_move(&mut 1, |__k| cpp_move_unsafe!(__k), || <Tracked>::default()));
        let __b: *mut Tracked =
            &mut (*m1.subscript_move(&mut 2, |__k| cpp_move_unsafe!(__k), || <Tracked>::default()));
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(
        (((*m1.subscript_move(&mut 1, |__k| cpp_move_unsafe!(__k), || <Tracked>::default())).v)
            == (20))
            && (((*m1.subscript_move(
                &mut 2,
                |__k| cpp_move_unsafe!(__k),
                || <Tracked>::default()
            ))
            .v) == (10))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let __a: *mut UnsafeMap<i32, (i32, Tracked)> = &mut m1;
        let __b: *mut UnsafeMap<i32, (i32, Tracked)> = &mut m2;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(
        ((m1.len()) == (1_usize))
            && (((*m1.subscript_move(
                &mut 3,
                |__k| cpp_move_unsafe!(__k),
                || <Tracked>::default()
            ))
            .v) == (30))
    );
    assert!(
        (((m2.len()) == (2_usize))
            && (((*m2.subscript_move(
                &mut 1,
                |__k| cpp_move_unsafe!(__k),
                || <Tracked>::default()
            ))
            .v) == (20)))
            && (((*m2.subscript_move(
                &mut 2,
                |__k| cpp_move_unsafe!(__k),
                || <Tracked>::default()
            ))
            .v) == (10))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut arr: [Tracked; 3] = [
        {
            let mut __v: Tracked = <Tracked>::zero_init();
            Tracked::construct_1(&mut __v, { 1 });
            __v
        },
        {
            let mut __v: Tracked = <Tracked>::zero_init();
            Tracked::construct_1(&mut __v, { 2 });
            __v
        },
        {
            let mut __v: Tracked = <Tracked>::zero_init();
            Tracked::construct_1(&mut __v, { 3 });
            __v
        },
    ];
    {
        let __a: *mut Tracked = &mut arr[(0) as usize];
        let __b: *mut Tracked = &mut arr[(2) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((arr[(0) as usize].v) == (3)) && ((arr[(2) as usize].v) == (1)));
    {
        let __a: *mut Tracked = &mut arr[(1) as usize];
        let __b: *mut Tracked = &mut arr[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((arr[(1) as usize].v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut vec_: Vec<Tracked> = Vec::new();
    vec_.push_mut({
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct_1(&mut __v, { 4 });
        __v
    });
    vec_.push_mut({
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct_1(&mut __v, { 5 });
        __v
    });
    {
        let __a: *mut Tracked = &mut vec_[(0_usize)];
        let __b: *mut Tracked = &mut vec_[(1_usize)];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((vec_[(0_usize)].v) == (5)) && ((vec_[(1_usize)].v) == (4)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut pairs: [Pair; 2] = [
        Pair {
            x: {
                let mut __v: Tracked = <Tracked>::zero_init();
                Tracked::construct_1(&mut __v, { 6 });
                __v
            },
            y: {
                let mut __v: Tracked = <Tracked>::zero_init();
                Tracked::construct_1(&mut __v, { 7 });
                __v
            },
        },
        Pair {
            x: {
                let mut __v: Tracked = <Tracked>::zero_init();
                Tracked::construct_1(&mut __v, { 8 });
                __v
            },
            y: {
                let mut __v: Tracked = <Tracked>::zero_init();
                Tracked::construct_1(&mut __v, { 9 });
                __v
            },
        },
    ];
    let mut p: Pair = Pair {
        x: {
            let mut __v: Tracked = <Tracked>::zero_init();
            Tracked::construct_1(&mut __v, { 10 });
            __v
        },
        y: {
            let mut __v: Tracked = <Tracked>::zero_init();
            Tracked::construct_1(&mut __v, { 11 });
            __v
        },
    };
    {
        let __a: *mut Tracked = &mut pairs[(0) as usize].x;
        let __b: *mut Tracked = &mut p.y;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((pairs[(0) as usize].x.v) == (11)) && ((p.y.v) == (6)));
    {
        let __a: *mut Pair = &mut pairs[(0) as usize];
        let __b: *mut Pair = &mut pairs[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((pairs[(0) as usize].x.v) == (8)) && ((pairs[(1) as usize].x.v) == (11)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    {
        let __a: *mut Tracked = &mut p.x;
        let __b: *mut Tracked = &mut p.y;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((p.x.v) == (6)) && ((p.y.v) == (10)));
    {
        let __a: *mut Tracked = &mut pairs[(0) as usize].x;
        let __b: *mut Tracked = &mut pairs[(1) as usize].y;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((pairs[(0) as usize].x.v) == (7)) && ((pairs[(1) as usize].y.v) == (8)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut arrays: Arrays = <Arrays>::default();
    arrays.a[(0) as usize].v = 1;
    arrays.b[(1) as usize].v = 2;
    {
        let __a: *mut Tracked = &mut arrays.a[(0) as usize];
        let __b: *mut Tracked = &mut arrays.b[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((arrays.a[(0) as usize].v) == (2)) && ((arrays.b[(1) as usize].v) == (1)));
    {
        let __a: *mut Tracked = &mut arrays.a[(0) as usize];
        let __b: *mut Tracked = &mut arrays.a[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((arrays.a[(0) as usize].v) == (0)) && ((arrays.a[(1) as usize].v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut grid: Vec<Vec<Tracked>> = Vec::from_fn(2_usize, |_| Default::default());
    grid[(0_usize)].push_mut({
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct_1(&mut __v, { 1 });
        __v
    });
    grid[(0_usize)].push_mut({
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct_1(&mut __v, { 2 });
        __v
    });
    grid[(1_usize)].push_mut({
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct_1(&mut __v, { 3 });
        __v
    });
    {
        let __a: *mut Tracked = &mut grid[(0_usize)][(1_usize)];
        let __b: *mut Tracked = &mut grid[(1_usize)][(0_usize)];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((grid[(0_usize)][(1_usize)].v) == (3)) && ((grid[(1_usize)][(0_usize)].v) == (2)));
    {
        let __a: *mut Vec<Tracked> = &mut grid[(0_usize)];
        let __b: *mut Vec<Tracked> = &mut grid[(1_usize)];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((grid[(0_usize)].len()) == (1_usize)) && ((grid[(0_usize)][(0_usize)].v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut maps: [UnsafeMap<i32, (i32, Tracked)>; 2] =
        std::array::from_fn::<_, 2, _>(|_| UnsafeMap::new());
    (unsafe {
        let mut _o: Tracked = {
            let mut __v: Tracked = <Tracked>::zero_init();
            Tracked::construct_1(&mut __v, { 1 });
            __v
        };
        MoveAssignableUnsafe::move_assign(
            &mut (*maps[(0) as usize].subscript_move(
                &mut 1,
                |__k| cpp_move_unsafe!(__k),
                || <Tracked>::default(),
            )),
            &mut _o,
        )
    });
    (unsafe {
        let mut _o: Tracked = {
            let mut __v: Tracked = <Tracked>::zero_init();
            Tracked::construct_1(&mut __v, { 2 });
            __v
        };
        MoveAssignableUnsafe::move_assign(
            &mut (*maps[(1) as usize].subscript_move(
                &mut 2,
                |__k| cpp_move_unsafe!(__k),
                || <Tracked>::default(),
            )),
            &mut _o,
        )
    });
    {
        let __a: *mut UnsafeMap<i32, (i32, Tracked)> = &mut maps[(0) as usize];
        let __b: *mut UnsafeMap<i32, (i32, Tracked)> = &mut maps[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(
        ((maps[(0) as usize].len()) == (1_usize))
            && (((*maps[(0) as usize].subscript_move(
                &mut 2,
                |__k| cpp_move_unsafe!(__k),
                || <Tracked>::default()
            ))
            .v) == (2))
    );
    assert!(
        ((maps[(1) as usize].len()) == (1_usize))
            && (((*maps[(1) as usize].subscript_move(
                &mut 1,
                |__k| cpp_move_unsafe!(__k),
                || <Tracked>::default()
            ))
            .v) == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    let mut c1: CopyOnly = {
        let mut __v: CopyOnly = <CopyOnly>::zero_init();
        CopyOnly::construct(&mut __v, { 1 });
        __v
    };
    let _dtor_c1 = std::mem::DropGuard::new(&raw mut c1, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let mut c2: CopyOnly = {
        let mut __v: CopyOnly = <CopyOnly>::zero_init();
        CopyOnly::construct(&mut __v, { 2 });
        __v
    };
    let _dtor_c2 = std::mem::DropGuard::new(&raw mut c2, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    {
        let __a: *mut CopyOnly = &mut c1;
        let __b: *mut CopyOnly = &mut c2;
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
            CopyOnly::construct(&mut __v, { 3 });
            __v
        },
        y: {
            let mut __v: CopyOnly = <CopyOnly>::zero_init();
            CopyOnly::construct(&mut __v, { 4 });
            __v
        },
    };
    let _dtor_cp = std::mem::DropGuard::new(&raw mut cp, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    {
        let __a: *mut CopyOnly = &mut cp.x;
        let __b: *mut CopyOnly = &mut cp.y;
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
            CopyOnly::construct(&mut __v, { 5 });
            __v
        },
        {
            let mut __v: CopyOnly = <CopyOnly>::zero_init();
            CopyOnly::construct(&mut __v, { 6 });
            __v
        },
    ];
    {
        let __a: *mut CopyOnly = &mut carr[(0) as usize];
        let __b: *mut CopyOnly = &mut carr[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((carr[(0) as usize].v) == (6)) && ((carr[(1) as usize].v) == (5)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_1)) == (9))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_2)) == (3))
    );
    let mut mv1: Moved = {
        let mut __v: Moved = <Moved>::zero_init();
        Moved::construct(&mut __v, { 1 });
        __v
    };
    let _dtor_mv1 = std::mem::DropGuard::new(&raw mut mv1, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let mut mv2: Moved = {
        let mut __v: Moved = <Moved>::zero_init();
        Moved::construct(&mut __v, { 2 });
        __v
    };
    let _dtor_mv2 = std::mem::DropGuard::new(&raw mut mv2, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    {
        let __a: *mut Moved = &mut mv1;
        let __b: *mut Moved = &mut mv2;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((mv1.v) == (2)) && ((mv2.v) == (1)));
    assert!((unsafe { swapped_once_6() }));
    let mut mp: MovedPair = MovedPair {
        x: {
            let mut __v: Moved = <Moved>::zero_init();
            Moved::construct(&mut __v, { 3 });
            __v
        },
        y: {
            let mut __v: Moved = <Moved>::zero_init();
            Moved::construct(&mut __v, { 4 });
            __v
        },
    };
    let _dtor_mp = std::mem::DropGuard::new(&raw mut mp, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    {
        let __a: *mut Moved = &mut mp.x;
        let __b: *mut Moved = &mut mp.y;
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((mp.x.v) == (4)) && ((mp.y.v) == (3)));
    assert!((unsafe { swapped_once_6() }));
    let mut marr: [Moved; 2] = [
        {
            let mut __v: Moved = <Moved>::zero_init();
            Moved::construct(&mut __v, { 5 });
            __v
        },
        {
            let mut __v: Moved = <Moved>::zero_init();
            Moved::construct(&mut __v, { 6 });
            __v
        },
    ];
    {
        let __a: *mut Moved = &mut marr[(0) as usize];
        let __b: *mut Moved = &mut marr[(1) as usize];
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((marr[(0) as usize].v) == (6)) && ((marr[(1) as usize].v) == (5)));
    assert!((unsafe { swapped_once_6() }));
    {
        let __a: *mut Moved = &mut mv1;
        let __b: *mut Moved = &mut mv1;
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
        let __a: *mut Owner = &mut o1;
        let __b: *mut Owner = &mut o2;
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
