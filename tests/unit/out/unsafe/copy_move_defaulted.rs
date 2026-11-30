extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct Inner {
    pub x: i32,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct Explicit {
    pub v: i32,
    pub inner: Inner,
    pub arr: [i32; 2],
}
impl Explicit {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
        (&raw mut self.inner).write(Inner { x: ((v) * (10)) });
        (&raw mut self.arr).write([v, ((v) + (1))]);
    }
}
impl DestructibleUnsafe for Explicit {
    unsafe fn destroy(&mut self) {}
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct Implicit {
    pub v: i32,
    pub inner: Inner,
    pub arr: [i32; 2],
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct DefaultCopyUserMove {
    pub v: i32,
}
impl DefaultCopyUserMove {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl MoveConstructibleUnsafe for DefaultCopyUserMove {
    unsafe fn move_constructor(&mut self, o: *mut DefaultCopyUserMove) {
        (&raw mut self.v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignableUnsafe for DefaultCopyUserMove {
    unsafe fn move_assign(&mut self, o: *mut DefaultCopyUserMove) -> *mut DefaultCopyUserMove {
        self.v = (*o).v;
        (*o).v = 0;
        return &mut (*(self as *mut DefaultCopyUserMove));
    }
}
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct UserCopyDefaultMove {
    pub v: i32,
}
impl UserCopyDefaultMove {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl CopyConstructibleUnsafe for UserCopyDefaultMove {
    unsafe fn copy_constructor(&mut self, o: *const UserCopyDefaultMove) {
        (&raw mut self.v).write((((*o).v) + (100)));
    }
}
impl MoveConstructibleUnsafe for UserCopyDefaultMove {
    unsafe fn move_constructor(&mut self, _a0: *mut UserCopyDefaultMove) {
        (&raw mut self.v).write((*_a0).v);
    }
}
impl CopyAssignableUnsafe for UserCopyDefaultMove {
    unsafe fn copy_assign(&mut self, o: *const UserCopyDefaultMove) -> *mut UserCopyDefaultMove {
        self.v = (((*o).v) + (100));
        return &mut (*(self as *mut UserCopyDefaultMove));
    }
}
impl MoveAssignableUnsafe for UserCopyDefaultMove {
    unsafe fn move_assign(&mut self, _a0: *mut UserCopyDefaultMove) -> *mut UserCopyDefaultMove {
        self.v = (*_a0).v;
        return &mut (*(self as *mut UserCopyDefaultMove));
    }
}
impl Clone for UserCopyDefaultMove {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: UserCopyDefaultMove = <UserCopyDefaultMove>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const UserCopyDefaultMove);
            __v
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DestructibleUnsafe, SwappableUnsafe, Default,
)]
#[cpp_from(i32, construct, value)]
pub struct Buffer {
    pub data: Vec<i32>,
    pub rows: Vec<Vec<i32>>,
    pub n: i32,
    pub arr: [i32; 2],
}
impl Buffer {
    pub unsafe fn construct(&mut self, mut n: i32) {
        (&raw mut self.data).write(vec![n; (n as usize)]);
        (&raw mut self.rows).write(Vec::new());
        (&raw mut self.n).write(n);
        (&raw mut self.arr).write([n, ((n) + (1))]);
        {
            let a0_clone = self.data.clone();
            self.rows.push(a0_clone)
        };
    }
}
impl MoveConstructibleUnsafe for Buffer {
    unsafe fn move_constructor(&mut self, _a0: *mut Buffer) {
        (&raw mut self.data).write(std::mem::take(&mut (*_a0).data));
        (&raw mut self.rows).write(std::mem::take(&mut (*_a0).rows));
        (&raw mut self.n).write((*_a0).n);
        (&raw mut self.arr).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            (*_a0).arr[(__i)]
        }));
    }
}
impl MoveAssignableUnsafe for Buffer {
    unsafe fn move_assign(&mut self, _a0: *mut Buffer) -> *mut Buffer {
        {
            self.data = std::mem::take(&mut (*_a0).data);
        };
        {
            self.rows = std::mem::take(&mut (*_a0).rows);
        };
        self.n = (*_a0).n;
        {
            let mut __tmp_0 = { ((&mut self.arr as *mut [i32; 2]) as *mut ::libc::c_void) };
            let mut __tmp_1 = { ((&mut (*_a0).arr as *mut [i32; 2]) as *const ::libc::c_void) };
            if 8_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 8_usize)
            }
            __tmp_0
        };
        return &mut (*(self as *mut Buffer));
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe, Default)]
pub struct Owner {
    pub data: Vec<i32>,
    pub n: i32,
    pub arr: [i32; 2],
    pub p: Option<Box<i32>>,
}
impl MoveConstructibleUnsafe for Owner {
    unsafe fn move_constructor(&mut self, _a0: *mut Owner) {
        (&raw mut self.data).write(std::mem::take(&mut (*_a0).data));
        (&raw mut self.n).write((*_a0).n);
        (&raw mut self.arr).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            (*_a0).arr[(__i)]
        }));
        (&raw mut self.p).write((*_a0).p.take());
    }
}
impl MoveAssignableUnsafe for Owner {
    unsafe fn move_assign(&mut self, _a0: *mut Owner) -> *mut Owner {
        {
            self.data = std::mem::take(&mut (*_a0).data);
        };
        self.n = (*_a0).n;
        {
            let mut __tmp_2 = { ((&mut self.arr as *mut [i32; 2]) as *mut ::libc::c_void) };
            let mut __tmp_3 = { ((&mut (*_a0).arr as *mut [i32; 2]) as *const ::libc::c_void) };
            if 8_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 8_usize)
            }
            __tmp_2
        };
        {
            self.p = (*_a0).p.take();
        };
        return &mut (*(self as *mut Owner));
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
    CopyAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct Copyable {
    pub data: Vec<i32>,
}
impl MoveConstructibleUnsafe for Copyable {
    unsafe fn move_constructor(&mut self, _a0: *mut Copyable) {
        (&raw mut self.data).write(std::mem::take(&mut (*_a0).data));
    }
}
impl MoveAssignableUnsafe for Copyable {
    unsafe fn move_assign(&mut self, _a0: *mut Copyable) -> *mut Copyable {
        {
            self.data = std::mem::take(&mut (*_a0).data);
        };
        return &mut (*(self as *mut Copyable));
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, SwappableUnsafe, Default)]
#[cpp_from(i32, construct, value)]
pub struct Holder {
    pub inner: Inner,
    pub e: Explicit,
    pub p: Option<Box<i32>>,
}
impl Holder {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.inner).write(Inner { x: v });
        (&raw mut self.e).write({
            let mut __v: Explicit = <Explicit>::zero_init();
            Explicit::construct(&mut __v, { v });
            __v
        });
        (&raw mut self.p).write(None);
    }
}
impl MoveConstructibleUnsafe for Holder {
    unsafe fn move_constructor(&mut self, _a0: *mut Holder) {
        (&raw mut self.inner).write((*_a0).inner);
        (&raw mut self.e).write((*_a0).e.clone());
        (&raw mut self.p).write((*_a0).p.take());
    }
}
impl MoveAssignableUnsafe for Holder {
    unsafe fn move_assign(&mut self, _a0: *mut Holder) -> *mut Holder {
        self.inner = (*_a0).inner;
        self.e = ((*_a0).e).clone();
        {
            self.p = (*_a0).p.take();
        };
        return &mut (*(self as *mut Holder));
    }
}
impl DestructibleUnsafe for Holder {
    unsafe fn destroy(&mut self) {
        DestructibleUnsafe::destroy(&mut self.e);
    }
}
pub unsafe fn same_0(a: *const Explicit, b: *const Explicit) -> bool {
    return (((((*a).v) == ((*b).v)) && (((*a).inner.x) == ((*b).inner.x)))
        && (((*a).arr[(0) as usize]) == ((*b).arr[(0) as usize])))
        && (((*a).arr[(1) as usize]) == ((*b).arr[(1) as usize]));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Explicit = {
        let mut __v: Explicit = <Explicit>::zero_init();
        Explicit::construct(&mut __v, { 1 });
        __v
    };
    let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let mut b: Explicit = a.clone();
    let _dtor_b = std::mem::DropGuard::new(&raw mut b, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let mut c: Explicit = a.clone();
    let _dtor_c = std::mem::DropGuard::new(&raw mut c, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let mut d: Explicit = a.clone();
    let _dtor_d = std::mem::DropGuard::new(&raw mut d, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    assert!(
        ((unsafe { same_0(&b, &a,) }) && (unsafe { same_0(&c, &a,) }))
            && (unsafe { same_0(&d, &a,) })
    );
    let mut e: Explicit = {
        let mut __v: Explicit = <Explicit>::zero_init();
        Explicit::construct(&mut __v, { 2 });
        __v
    };
    let _dtor_e = std::mem::DropGuard::new(&raw mut e, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let mut f: Explicit = {
        let mut __v: Explicit = <Explicit>::zero_init();
        Explicit::construct(&mut __v, { 3 });
        __v
    };
    let _dtor_f = std::mem::DropGuard::new(&raw mut f, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    e = (b).clone();
    f = (c).clone();
    assert!((unsafe { same_0(&e, &b,) }) && (unsafe { same_0(&f, &c,) }));
    let mut g: Explicit = {
        let mut __v: Explicit = <Explicit>::zero_init();
        Explicit::construct(&mut __v, { 4 });
        __v
    };
    let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    g = {
        e = (f).clone();
        (e).clone()
    };
    assert!((unsafe { same_0(&g, &f,) }) && (unsafe { same_0(&e, &f,) }));
    let mut i: Implicit = Implicit {
        v: 5,
        inner: Inner { x: 50 },
        arr: [5, 6],
    };
    let mut j: Implicit = i;
    let mut k: Implicit = i;
    assert!((((j.v) == (5)) && ((j.inner.x) == (50))) && ((j.arr[(1) as usize]) == (6)));
    assert!(((i.v) == (5)) && ((k.v) == (5)));
    let mut l: Implicit = Implicit {
        v: 0,
        inner: Inner { x: 0 },
        arr: [0, 0],
    };
    l = j;
    assert!((((l.v) == (5)) && ((l.inner.x) == (50))) && ((l.arr[(0) as usize]) == (5)));
    let mut vec_: Vec<Explicit> = Vec::new();
    {
        let a0_clone = b.clone();
        vec_.push(a0_clone)
    };
    {
        let __a1 = {
            let mut __v: Explicit = <Explicit>::zero_init();
            Explicit::construct(&mut __v, { 9 });
            __v
        };
        vec_.push(__a1)
    };
    assert!(((vec_[(0_usize)].v) == (1)) && ((vec_[(1_usize)].v) == (9)));
    let mut m: DefaultCopyUserMove = {
        let mut __v: DefaultCopyUserMove = <DefaultCopyUserMove>::zero_init();
        DefaultCopyUserMove::construct(&mut __v, { 7 });
        __v
    };
    let mut m1: DefaultCopyUserMove = m;
    let mut m2: DefaultCopyUserMove = {
        let mut __v: DefaultCopyUserMove = <DefaultCopyUserMove>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut m });
        __v
    };
    assert!((((m1.v) == (7)) && ((m2.v) == (7))) && ((m.v) == (0)));
    let mut m3: DefaultCopyUserMove = {
        let mut __v: DefaultCopyUserMove = <DefaultCopyUserMove>::zero_init();
        DefaultCopyUserMove::construct(&mut __v, { 1 });
        __v
    };
    let mut m4: DefaultCopyUserMove = {
        let mut __v: DefaultCopyUserMove = <DefaultCopyUserMove>::zero_init();
        DefaultCopyUserMove::construct(&mut __v, { 1 });
        __v
    };
    m3 = m1;
    (unsafe { MoveAssignableUnsafe::move_assign(&mut m4, &mut m1) });
    assert!((((m3.v) == (7)) && ((m4.v) == (7))) && ((m1.v) == (0)));
    let mut u: UserCopyDefaultMove = {
        let mut __v: UserCopyDefaultMove = <UserCopyDefaultMove>::zero_init();
        UserCopyDefaultMove::construct(&mut __v, { 8 });
        __v
    };
    let mut u1: UserCopyDefaultMove = {
        let mut __v: UserCopyDefaultMove = <UserCopyDefaultMove>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &u });
        __v
    };
    let mut u2: UserCopyDefaultMove = {
        let mut __v: UserCopyDefaultMove = <UserCopyDefaultMove>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut u });
        __v
    };
    assert!((((u1.v) == (108)) && ((u2.v) == (8))) && ((u.v) == (8)));
    let mut u3: UserCopyDefaultMove = {
        let mut __v: UserCopyDefaultMove = <UserCopyDefaultMove>::zero_init();
        UserCopyDefaultMove::construct(&mut __v, { 1 });
        __v
    };
    let mut u4: UserCopyDefaultMove = {
        let mut __v: UserCopyDefaultMove = <UserCopyDefaultMove>::zero_init();
        UserCopyDefaultMove::construct(&mut __v, { 1 });
        __v
    };
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut u3, &u2) });
    (unsafe { MoveAssignableUnsafe::move_assign(&mut u4, &mut u2) });
    assert!(((u3.v) == (108)) && ((u4.v) == (8)));
    let mut p: Buffer = {
        let mut __v: Buffer = <Buffer>::zero_init();
        Buffer::construct(&mut __v, { 3 });
        __v
    };
    let mut q: Buffer = {
        let mut __v: Buffer = <Buffer>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut p });
        __v
    };
    assert!(
        ((((q.n) == (3)) && ((q.data.len()) == (3_usize))) && ((q.data[(2_usize)]) == (3)))
            && (p.data.is_empty())
    );
    let mut r: Buffer = {
        let mut __v: Buffer = <Buffer>::zero_init();
        Buffer::construct(&mut __v, { 1 });
        __v
    };
    (unsafe { MoveAssignableUnsafe::move_assign(&mut r, &mut q) });
    assert!(
        ((((r.n) == (3)) && ((r.data.len()) == (3_usize))) && ((r.arr[(1) as usize]) == (4)))
            && (q.data.is_empty())
    );
    assert!(
        (((r.rows.len()) == (1_usize)) && ((r.rows[(0_usize)].len()) == (3_usize)))
            && (q.rows.is_empty())
    );
    let mut bufs: Vec<Buffer> = Vec::new();
    {
        let __a1 = {
            let mut __v: Buffer = <Buffer>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut r });
            __v
        };
        bufs.push(__a1)
    };
    {
        let mut __tmp_4 = {
            {
                let mut __v: Buffer = <Buffer>::zero_init();
                MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut bufs[(0_usize)] });
                __v
            }
        };
        bufs.push_mut(__tmp_4)
    };
    assert!(
        (((bufs[(1_usize)].n) == (3)) && ((bufs[(1_usize)].data.len()) == (3_usize)))
            && (bufs[(0_usize)].data.is_empty())
    );
    let mut o1: Owner = <Owner>::default();
    {
        let __a1 = 5;
        o1.data.push(__a1)
    };
    o1.n = 5;
    o1.arr[(0) as usize] = 5;
    o1.arr[(1) as usize] = 6;
    {
        let _a0: *mut i32 = (Box::leak(Box::new(7)) as *mut i32);
        o1.p = if _a0.is_null() {
            None
        } else {
            Some(Box::from_raw(_a0))
        }
    };
    let mut o2: Owner = {
        let mut __v: Owner = <Owner>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut o1 });
        __v
    };
    assert!(
        ((((o2.n) == (5)) && ((o2.data.len()) == (1_usize))) && ((o2.arr[(1) as usize]) == (6)))
            && ((*o2
                .p
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                == (7))
    );
    assert!(
        (o1.data.is_empty())
            && ((o1
                .p
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null())
    );
    let mut o3: Owner = <Owner>::default();
    (unsafe { MoveAssignableUnsafe::move_assign(&mut o3, &mut o2) });
    assert!(
        ((((o3.n) == (5)) && ((o3.data[(0_usize)]) == (5))) && ((o3.arr[(0) as usize]) == (5)))
            && ((*o3
                .p
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                == (7))
    );
    assert!(
        (o2.data.is_empty())
            && ((o2
                .p
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null())
    );
    let mut c1: Copyable = Copyable {
        data: Vec::from([1, 2]),
    };
    let mut c2: Copyable = c1.clone();
    let mut c3: Copyable = {
        let mut __v: Copyable = <Copyable>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut c1 });
        __v
    };
    assert!(((c2.data.len()) == (2_usize)) && ((c3.data.len()) == (2_usize)));
    assert!(c1.data.is_empty());
    let mut c4: Copyable = <Copyable>::default();
    (unsafe { MoveAssignableUnsafe::move_assign(&mut c4, &mut c3) });
    assert!(((c4.data[(1_usize)]) == (2)) && (c3.data.is_empty()));
    let mut h1: Holder = {
        let mut __v: Holder = <Holder>::zero_init();
        Holder::construct(&mut __v, { 4 });
        __v
    };
    let _dtor_h1 = std::mem::DropGuard::new(&raw mut h1, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    {
        let _a0: *mut i32 = (Box::leak(Box::new(9)) as *mut i32);
        h1.p = if _a0.is_null() {
            None
        } else {
            Some(Box::from_raw(_a0))
        }
    };
    let mut h2: Holder = {
        let mut __v: Holder = <Holder>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut h1 });
        __v
    };
    let _dtor_h2 = std::mem::DropGuard::new(&raw mut h2, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    assert!(
        ((((h2.inner.x) == (4)) && ((h2.e.v) == (4)))
            && ((*h2
                .p
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                == (9)))
            && ((h1
                .p
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null())
    );
    let mut h3: Holder = {
        let mut __v: Holder = <Holder>::zero_init();
        Holder::construct(&mut __v, { 1 });
        __v
    };
    let _dtor_h3 = std::mem::DropGuard::new(&raw mut h3, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    (unsafe { MoveAssignableUnsafe::move_assign(&mut h3, &mut h2) });
    assert!(
        ((((h3.inner.x) == (4)) && ((h3.e.arr[(1) as usize]) == (5)))
            && ((*h3
                .p
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                == (9)))
            && ((h2
                .p
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null())
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
