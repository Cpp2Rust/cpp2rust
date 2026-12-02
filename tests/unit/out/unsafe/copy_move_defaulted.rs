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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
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
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign, move_assign)]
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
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
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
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
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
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
impl CopyAssignableUnsafe for UserCopyDefaultMove {
    unsafe fn copy_assign(&mut self, o: *const UserCopyDefaultMove) -> *mut UserCopyDefaultMove {
        self.v = (((*o).v) + (100));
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
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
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
    pub data: Vec<i32>,
    pub n: i32,
    pub arr: [i32; 2],
    pub p: Option<Box<i32>>,
}
impl Owner {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.data).write(Vec::new());
        (&raw mut self.n).write(0_i32);
        (&raw mut self.arr).write([0_i32; 2]);
        (&raw mut self.p).write(None);
    }
}
impl DefaultConstructibleUnsafe for Owner {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Owner::construct_1(&mut *self);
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
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
pub struct Copyable {
    pub data: Vec<i32>,
}
impl Copyable {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.data).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for Copyable {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Copyable::construct_1(&mut *self);
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
#[cpp_from(i32, construct, value)]
pub struct Holder {
    pub inner: Inner,
    #[destroy]
    pub e: Explicit,
    pub p: Option<Box<i32>>,
}
impl Holder {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.inner).write(Inner { x: v });
        Explicit::construct(&mut self.e, { v });
        (&raw mut self.p).write(None);
    }
}
pub unsafe fn same_0(a: *const Explicit, b: *const Explicit) -> bool {
    return (((((*a).v) == ((*b).v)) && (((*a).inner.x) == ((*b).inner.x)))
        && (((*a).arr[(0) as usize]) == ((*b).arr[(0) as usize])))
        && (((*a).arr[(1) as usize]) == ((*b).arr[(1) as usize]));
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct SeesThis {
    pub self_: *mut SeesThis,
}
impl SeesThis {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.self_).write(std::ptr::null_mut());
    }
}
impl CopyAssignableUnsafe for SeesThis {
    unsafe fn copy_assign(&mut self, _a0: *const SeesThis) -> *mut SeesThis {
        self.self_ = (self as *mut SeesThis);
        return &mut (*(self as *mut SeesThis));
    }
}
impl MoveAssignableUnsafe for SeesThis {
    unsafe fn move_assign(&mut self, _a0: *mut SeesThis) -> *mut SeesThis {
        self.self_ = (self as *mut SeesThis);
        return &mut (*(self as *mut SeesThis));
    }
}
impl DefaultConstructibleUnsafe for SeesThis {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            SeesThis::construct_1(&mut *self);
        }
    }
}
impl Default for SeesThis {
    fn default() -> Self {
        unsafe {
            SeesThis {
                self_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, Default)]
#[memberwise(copy_assign, move_assign)]
pub struct HasSeesThis {
    pub s: SeesThis,
    pub v: Vec<i32>,
}
impl HasSeesThis {
    pub unsafe fn construct_1(&mut self) {
        SeesThis::construct_1(&mut self.s);
        (&raw mut self.v).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for HasSeesThis {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            HasSeesThis::construct_1(&mut *self);
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe)]
pub struct Counted_int_ {
    pub v: i32,
    pub moves: i32,
}
impl Counted_int_ {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.v).write(0_i32);
        (&raw mut self.moves).write(0);
    }
}
impl MoveConstructibleUnsafe for Counted_int_ {
    unsafe fn move_constructor(&mut self, o: *mut Counted_int_) {
        (&raw mut self.v).write((*o).v);
        (&raw mut self.moves).write((((*o).moves) + (1)));
    }
}
impl MoveAssignableUnsafe for Counted_int_ {
    unsafe fn move_assign(&mut self, o: *mut Counted_int_) -> *mut Counted_int_ {
        self.v = (*o).v;
        self.moves = (((*o).moves) + (1));
        return &mut (*(self as *mut Counted_int_));
    }
}
impl DefaultConstructibleUnsafe for Counted_int_ {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Counted_int_::construct(&mut *self);
        }
    }
}
impl Default for Counted_int_ {
    fn default() -> Self {
        unsafe { Counted_int_ { v: 0_i32, moves: 0 } }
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
#[memberwise(move_constructor, move_assign)]
pub struct HasCounted {
    pub c: Counted_int_,
    pub w: Vec<i32>,
}
impl HasCounted {
    pub unsafe fn construct_1(&mut self) {
        Counted_int_::construct(&mut self.c);
        (&raw mut self.w).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for HasCounted {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            HasCounted::construct_1(&mut *self);
        }
    }
}
#[repr(C)]
#[derive(
    VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DestructibleUnsafe, SwappableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
pub struct CtorSeesThis {
    pub self_: *mut CtorSeesThis,
    pub id: i32,
}
impl CtorSeesThis {
    pub unsafe fn construct_2(&mut self) {
        (&raw mut self.self_).write((self as *mut CtorSeesThis));
        (&raw mut self.id).write(0);
    }
    pub unsafe fn construct_1(&mut self, mut id: i32) {
        CtorSeesThis::construct_2(&mut *self);
        self.id = id;
    }
}
impl CopyConstructibleUnsafe for CtorSeesThis {
    unsafe fn copy_constructor(&mut self, _a0: *const CtorSeesThis) {
        (&raw mut self.self_).write((self as *mut CtorSeesThis));
        (&raw mut self.id).write(0);
    }
}
impl MoveConstructibleUnsafe for CtorSeesThis {
    unsafe fn move_constructor(&mut self, _a0: *mut CtorSeesThis) {
        (&raw mut self.self_).write((self as *mut CtorSeesThis));
        (&raw mut self.id).write(0);
    }
}
impl CopyAssignableUnsafe for CtorSeesThis {
    unsafe fn copy_assign(&mut self, _a0: *const CtorSeesThis) -> *mut CtorSeesThis {
        return &mut (*(self as *mut CtorSeesThis));
    }
}
impl MoveAssignableUnsafe for CtorSeesThis {
    unsafe fn move_assign(&mut self, _a0: *mut CtorSeesThis) -> *mut CtorSeesThis {
        return &mut (*(self as *mut CtorSeesThis));
    }
}
impl Clone for CtorSeesThis {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: CtorSeesThis = <CtorSeesThis>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const CtorSeesThis);
            __v
        }
    }
}
impl DefaultConstructibleUnsafe for CtorSeesThis {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            CtorSeesThis::construct_2(&mut *self);
        }
    }
}
impl Default for CtorSeesThis {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CtorSeesThis = <CtorSeesThis>::zero_init();
                CtorSeesThis::construct_2(&mut __v);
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
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct HasCtorSeesThis {
    pub x: CtorSeesThis,
    pub v: Vec<i32>,
}
impl HasCtorSeesThis {
    pub unsafe fn construct_1(&mut self) {
        CtorSeesThis::construct_2(&mut self.x);
        (&raw mut self.v).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for HasCtorSeesThis {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            HasCtorSeesThis::construct_1(&mut *self);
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
    MemberwiseUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct InitsCtorSeesThis {
    pub x: CtorSeesThis,
    pub y: CtorSeesThis,
}
impl InitsCtorSeesThis {
    pub unsafe fn construct(&mut self) {
        CtorSeesThis::construct_1(&mut self.x, { 1 });
        CtorSeesThis::construct_1(&mut self.y, { 2 });
    }
}
impl DefaultConstructibleUnsafe for InitsCtorSeesThis {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            InitsCtorSeesThis::construct(&mut *self);
        }
    }
}
impl Default for InitsCtorSeesThis {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InitsCtorSeesThis = <InitsCtorSeesThis>::zero_init();
                InitsCtorSeesThis::construct(&mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct OutOfLineDefaulted {
    pub x: CtorSeesThis,
    pub v: i32,
}
impl OutOfLineDefaulted {
    pub unsafe fn construct(&mut self) {
        CtorSeesThis::construct_2(&mut self.x);
        (&raw mut self.v).write(1);
    }
}
impl CopyConstructibleUnsafe for OutOfLineDefaulted {
    unsafe fn copy_constructor(&mut self, _a0: *const OutOfLineDefaulted) {
        CopyConstructibleUnsafe::copy_constructor(&mut self.x, { &(*_a0).x });
        (&raw mut self.v).write((*_a0).v);
    }
}
impl Clone for OutOfLineDefaulted {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: OutOfLineDefaulted = <OutOfLineDefaulted>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const OutOfLineDefaulted);
            __v
        }
    }
}
impl DefaultConstructibleUnsafe for OutOfLineDefaulted {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            OutOfLineDefaulted::construct(&mut *self);
        }
    }
}
impl Default for OutOfLineDefaulted {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OutOfLineDefaulted = <OutOfLineDefaulted>::zero_init();
                OutOfLineDefaulted::construct(&mut __v);
                __v
            }
        }
    }
}
impl OutOfLineDefaulted {}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct OutOfLineAssign {
    pub s: SeesThis,
    pub v: i32,
    pub w: Vec<i32>,
}
impl OutOfLineAssign {
    pub unsafe fn construct_1(&mut self) {
        SeesThis::construct_1(&mut self.s);
        (&raw mut self.v).write(1);
        (&raw mut self.w).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for OutOfLineAssign {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            OutOfLineAssign::construct_1(&mut *self);
        }
    }
}
impl Default for OutOfLineAssign {
    fn default() -> Self {
        unsafe {
            OutOfLineAssign {
                s: <SeesThis>::default(),
                v: 1,
                w: Default::default(),
            }
        }
    }
}
impl CopyAssignableUnsafe for OutOfLineAssign {
    unsafe fn copy_assign(&mut self, _a0: *const OutOfLineAssign) -> *mut OutOfLineAssign {
        (unsafe {
            let _arg0: *const SeesThis = &(*_a0).s;
            CopyAssignableUnsafe::copy_assign(&mut self.s, _arg0)
        });
        self.v = (*_a0).v;
        {
            self.w = (*_a0).w.clone();
        };
        return &mut (*(self as *mut OutOfLineAssign));
    }
}
impl MoveAssignableUnsafe for OutOfLineAssign {
    unsafe fn move_assign(&mut self, _a0: *mut OutOfLineAssign) -> *mut OutOfLineAssign {
        (unsafe {
            let _arg0: *mut SeesThis = &mut (*_a0).s;
            MoveAssignableUnsafe::move_assign(&mut self.s, _arg0)
        });
        self.v = (*_a0).v;
        {
            self.w = std::mem::take(&mut (*_a0).w);
        };
        return &mut (*(self as *mut OutOfLineAssign));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Explicit = <Explicit>::zero_init();
    Explicit::construct(&mut a, { 1 });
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
    let mut e: Explicit = <Explicit>::zero_init();
    Explicit::construct(&mut e, { 2 });
    let _dtor_e = std::mem::DropGuard::new(&raw mut e, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let mut f: Explicit = <Explicit>::zero_init();
    Explicit::construct(&mut f, { 3 });
    let _dtor_f = std::mem::DropGuard::new(&raw mut f, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut e, &b) });
    (unsafe { MoveAssignableUnsafe::move_assign(&mut f, &mut c) });
    assert!((unsafe { same_0(&e, &b,) }) && (unsafe { same_0(&f, &c,) }));
    let mut g: Explicit = <Explicit>::zero_init();
    Explicit::construct(&mut g, { 4 });
    let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    (unsafe {
        CopyAssignableUnsafe::copy_assign(
            &mut g,
            &(*(unsafe { CopyAssignableUnsafe::copy_assign(&mut e, &f) })),
        )
    });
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
    let mut m: DefaultCopyUserMove = <DefaultCopyUserMove>::zero_init();
    DefaultCopyUserMove::construct(&mut m, { 7 });
    let mut m1: DefaultCopyUserMove = m;
    let mut m2: DefaultCopyUserMove = <DefaultCopyUserMove>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut m2, { &mut m });
    assert!((((m1.v) == (7)) && ((m2.v) == (7))) && ((m.v) == (0)));
    let mut m3: DefaultCopyUserMove = <DefaultCopyUserMove>::zero_init();
    DefaultCopyUserMove::construct(&mut m3, { 1 });
    let mut m4: DefaultCopyUserMove = <DefaultCopyUserMove>::zero_init();
    DefaultCopyUserMove::construct(&mut m4, { 1 });
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut m3, &m1) });
    (unsafe { MoveAssignableUnsafe::move_assign(&mut m4, &mut m1) });
    assert!((((m3.v) == (7)) && ((m4.v) == (7))) && ((m1.v) == (0)));
    let mut u: UserCopyDefaultMove = <UserCopyDefaultMove>::zero_init();
    UserCopyDefaultMove::construct(&mut u, { 8 });
    let mut u1: UserCopyDefaultMove = <UserCopyDefaultMove>::zero_init();
    CopyConstructibleUnsafe::copy_constructor(&mut u1, { &u });
    let mut u2: UserCopyDefaultMove = <UserCopyDefaultMove>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut u2, { &mut u });
    assert!((((u1.v) == (108)) && ((u2.v) == (8))) && ((u.v) == (8)));
    let mut u3: UserCopyDefaultMove = <UserCopyDefaultMove>::zero_init();
    UserCopyDefaultMove::construct(&mut u3, { 1 });
    let mut u4: UserCopyDefaultMove = <UserCopyDefaultMove>::zero_init();
    UserCopyDefaultMove::construct(&mut u4, { 1 });
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut u3, &u2) });
    (unsafe { MoveAssignableUnsafe::move_assign(&mut u4, &mut u2) });
    assert!(((u3.v) == (108)) && ((u4.v) == (8)));
    let mut p: Buffer = <Buffer>::zero_init();
    Buffer::construct(&mut p, { 3 });
    let mut q: Buffer = <Buffer>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut q, { &mut p });
    assert!(
        ((((q.n) == (3)) && ((q.data.len()) == (3_usize))) && ((q.data[(2_usize)]) == (3)))
            && (p.data.is_empty())
    );
    let mut r: Buffer = <Buffer>::zero_init();
    Buffer::construct(&mut r, { 1 });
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
        let mut __tmp_0 = {
            {
                let mut __v: Buffer = <Buffer>::zero_init();
                MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut bufs[(0_usize)] });
                __v
            }
        };
        bufs.push_mut(__tmp_0)
    };
    assert!(
        (((bufs[(1_usize)].n) == (3)) && ((bufs[(1_usize)].data.len()) == (3_usize)))
            && (bufs[(0_usize)].data.is_empty())
    );
    let mut o1: Owner = <Owner>::zero_init();
    Owner::construct_1(&mut o1);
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
    let mut o2: Owner = <Owner>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut o2, { &mut o1 });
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
    let mut o3: Owner = <Owner>::zero_init();
    Owner::construct_1(&mut o3);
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
    let mut c3: Copyable = <Copyable>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut c3, { &mut c1 });
    assert!(((c2.data.len()) == (2_usize)) && ((c3.data.len()) == (2_usize)));
    assert!(c1.data.is_empty());
    let mut c4: Copyable = <Copyable>::zero_init();
    Copyable::construct_1(&mut c4);
    (unsafe { MoveAssignableUnsafe::move_assign(&mut c4, &mut c3) });
    assert!(((c4.data[(1_usize)]) == (2)) && (c3.data.is_empty()));
    let mut h1: Holder = <Holder>::zero_init();
    Holder::construct(&mut h1, { 4 });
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
    let mut h2: Holder = <Holder>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut h2, { &mut h1 });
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
    let mut h3: Holder = <Holder>::zero_init();
    Holder::construct(&mut h3, { 1 });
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
    let mut t1: HasSeesThis = <HasSeesThis>::zero_init();
    HasSeesThis::construct_1(&mut t1);
    let mut t2: HasSeesThis = <HasSeesThis>::zero_init();
    HasSeesThis::construct_1(&mut t2);
    let mut t3: HasSeesThis = <HasSeesThis>::zero_init();
    HasSeesThis::construct_1(&mut t3);
    (unsafe { MoveAssignableUnsafe::move_assign(&mut t2, &mut t1) });
    assert!(((t2.s.self_) == (&mut t2.s as *mut SeesThis)));
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut t3, &t2) });
    assert!(((t3.s.self_) == (&mut t3.s as *mut SeesThis)));
    let mut k1: HasCounted = <HasCounted>::zero_init();
    HasCounted::construct_1(&mut k1);
    let mut k2: HasCounted = <HasCounted>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut k2, { &mut k1 });
    assert!(((k2.c.moves) == (1)));
    let mut k3: HasCounted = <HasCounted>::zero_init();
    HasCounted::construct_1(&mut k3);
    (unsafe { MoveAssignableUnsafe::move_assign(&mut k3, &mut k2) });
    assert!(((k3.c.moves) == (2)));
    {
        let mut d: CtorSeesThis = <CtorSeesThis>::zero_init();
        CtorSeesThis::construct_2(&mut d);
        assert!(((d.self_) == (&mut d as *mut CtorSeesThis)));
        let mut e: CtorSeesThis = <CtorSeesThis>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut e, { &d });
        assert!(((e.self_) == (&mut e as *mut CtorSeesThis)));
        let mut f: CtorSeesThis = <CtorSeesThis>::zero_init();
        CtorSeesThis::construct_1(&mut f, { 3 });
        assert!(((f.self_) == (&mut f as *mut CtorSeesThis)) && ((f.id) == (3)));
        let mut h1: HasCtorSeesThis = <HasCtorSeesThis>::zero_init();
        HasCtorSeesThis::construct_1(&mut h1);
        assert!(((h1.x.self_) == (&mut h1.x as *mut CtorSeesThis)));
        let mut h2: HasCtorSeesThis = <HasCtorSeesThis>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut h2, { &h1 });
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        let mut h3: HasCtorSeesThis = <HasCtorSeesThis>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut h3, { &mut h1 });
        assert!(((h3.x.self_) == (&mut h3.x as *mut CtorSeesThis)));
        (unsafe { MoveAssignableUnsafe::move_assign(&mut h2, &mut h3) });
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        (unsafe { CopyAssignableUnsafe::copy_assign(&mut h2, &h1) });
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        let mut i: InitsCtorSeesThis = <InitsCtorSeesThis>::zero_init();
        InitsCtorSeesThis::construct(&mut i);
        assert!(((i.x.self_) == (&mut i.x as *mut CtorSeesThis)) && ((i.x.id) == (1)));
        assert!(((i.y.self_) == (&mut i.y as *mut CtorSeesThis)) && ((i.y.id) == (2)));
        let mut p: *mut CtorSeesThis = {
            let __p: *mut CtorSeesThis = Box::leak(Box::new(<CtorSeesThis>::zero_init()));
            CtorSeesThis::construct_1(&mut *__p, { 4 });
            __p
        };
        assert!((((*p).self_) == (p)) && (((*p).id) == (4)));
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        let mut o1: OutOfLineDefaulted = <OutOfLineDefaulted>::zero_init();
        OutOfLineDefaulted::construct(&mut o1);
        assert!(((o1.v) == (1)) && ((o1.x.self_) == (&mut o1.x as *mut CtorSeesThis)));
        o1.v = 2;
        let mut o2: OutOfLineDefaulted = <OutOfLineDefaulted>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut o2, { &o1 });
        assert!(((o2.v) == (2)) && ((o2.x.self_) == (&mut o2.x as *mut CtorSeesThis)));
        let mut a1: OutOfLineAssign = <OutOfLineAssign>::zero_init();
        OutOfLineAssign::construct_1(&mut a1);
        let mut a2: OutOfLineAssign = <OutOfLineAssign>::zero_init();
        OutOfLineAssign::construct_1(&mut a2);
        let mut a3: OutOfLineAssign = <OutOfLineAssign>::zero_init();
        OutOfLineAssign::construct_1(&mut a3);
        a1.v = 3;
        {
            let __a1 = 4;
            a1.w.push(__a1)
        };
        (unsafe { CopyAssignableUnsafe::copy_assign(&mut a2, &a1) });
        assert!((((a2.v) == (3)) && ((a2.w.len()) == (1_usize))) && ((a1.w.len()) == (1_usize)));
        assert!(((a2.s.self_) == (&mut a2.s as *mut SeesThis)));
        (unsafe { MoveAssignableUnsafe::move_assign(&mut a3, &mut a2) });
        assert!(
            (((a3.v) == (3)) && ((a3.w.len()) == (1_usize)))
                && ((a3.s.self_) == (&mut a3.s as *mut SeesThis))
        );
        let r: *mut OutOfLineAssign =
            &mut (*(unsafe { CopyAssignableUnsafe::copy_assign(&mut a1, &a3) }));
        assert!(((r) == (&mut a1 as *mut OutOfLineAssign)));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
