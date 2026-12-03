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
    TriviallyDefaultConstructibleUnsafe,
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
    TriviallyDefaultConstructibleUnsafe,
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
    DefaultInitializableUnsafe,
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
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for DefaultCopyUserMove {
    unsafe fn constructor(&mut self, (o,): (RvalueRefUnsafe<DefaultCopyUserMove>,)) {
        let o = (o.as_ptr() as *mut DefaultCopyUserMove);
        (&raw mut self.v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for DefaultCopyUserMove {}
impl MoveAssignableUnsafe for DefaultCopyUserMove {
    unsafe fn move_assign(
        &mut self,
        o: RvalueRefUnsafe<DefaultCopyUserMove>,
    ) -> *mut DefaultCopyUserMove {
        let o = (o.as_ptr() as *mut DefaultCopyUserMove);
        self.v = (*o).v;
        (*o).v = 0;
        return &mut (*(self as *mut DefaultCopyUserMove));
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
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
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for UserCopyDefaultMove {
    unsafe fn constructor(&mut self, (o,): (LvalueRefUnsafe<Const<UserCopyDefaultMove>>,)) {
        let o = (o.as_ptr() as *const UserCopyDefaultMove);
        (&raw mut self.v).write((((*o).v) + (100)));
    }
}
impl CopyConstructibleUnsafe for UserCopyDefaultMove {}
impl CopyAssignableUnsafe for UserCopyDefaultMove {
    unsafe fn copy_assign(
        &mut self,
        o: LvalueRefUnsafe<Const<UserCopyDefaultMove>>,
    ) -> *mut UserCopyDefaultMove {
        let o = (o.as_ptr() as *const UserCopyDefaultMove);
        self.v = (((*o).v) + (100));
        return &mut (*(self as *mut UserCopyDefaultMove));
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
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
        (&raw mut self.data).write(Vec::from_fn((n as usize), |_| {
            copy_constructed_unsafe(&mut n)
        }));
        (&raw mut self.rows).write(Vec::new());
        (&raw mut self.n).write(n);
        (&raw mut self.arr).write([n, ((n) + (1))]);
        self.rows.push_copied(&mut self.data);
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
impl ConstructibleFromUnsafe<()> for Owner {
    unsafe fn constructor(&mut self, (): ()) {
        (&raw mut self.data).write(Vec::new());
        (&raw mut self.n).write(0_i32);
        (&raw mut self.arr).write([0_i32; 2]);
        (&raw mut self.p).write(None);
    }
}
impl DefaultConstructibleUnsafe for Owner {}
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
impl ConstructibleFromUnsafe<()> for Copyable {
    unsafe fn constructor(&mut self, (): ()) {
        (&raw mut self.data).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for Copyable {}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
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
        Explicit::construct(&mut self.e, v);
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
impl CopyAssignableUnsafe for SeesThis {
    unsafe fn copy_assign(&mut self, _a0: LvalueRefUnsafe<Const<SeesThis>>) -> *mut SeesThis {
        let _a0 = (_a0.as_ptr() as *const SeesThis);
        self.self_ = (self as *mut SeesThis);
        return &mut (*(self as *mut SeesThis));
    }
}
impl MoveAssignableUnsafe for SeesThis {
    unsafe fn move_assign(&mut self, _a0: RvalueRefUnsafe<SeesThis>) -> *mut SeesThis {
        let _a0 = (_a0.as_ptr() as *mut SeesThis);
        self.self_ = (self as *mut SeesThis);
        return &mut (*(self as *mut SeesThis));
    }
}
impl ConstructibleFromUnsafe<()> for SeesThis {
    unsafe fn constructor(&mut self, (): ()) {
        (&raw mut self.self_).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for SeesThis {}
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
impl ConstructibleFromUnsafe<()> for HasSeesThis {
    unsafe fn constructor(&mut self, (): ()) {
        <SeesThis as ConstructibleFromUnsafe<()>>::constructor(&mut self.s, ());
        (&raw mut self.v).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for HasSeesThis {}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe)]
pub struct Counted_int_ {
    pub v: i32,
    pub moves: i32,
}
impl ConstructibleFromUnsafe<()> for Counted_int_ {
    unsafe fn constructor(&mut self, (): ()) {
        (&raw mut self.v).write(0_i32);
        (&raw mut self.moves).write(0);
    }
}
impl DefaultConstructibleUnsafe for Counted_int_ {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Counted_int_ {
    unsafe fn constructor(&mut self, (o,): (RvalueRefUnsafe<Counted_int_>,)) {
        let o = (o.as_ptr() as *mut Counted_int_);
        (&raw mut self.v).write((*o).v);
        (&raw mut self.moves).write((((*o).moves) + (1)));
    }
}
impl MoveConstructibleUnsafe for Counted_int_ {}
impl MoveAssignableUnsafe for Counted_int_ {
    unsafe fn move_assign(&mut self, o: RvalueRefUnsafe<Counted_int_>) -> *mut Counted_int_ {
        let o = (o.as_ptr() as *mut Counted_int_);
        self.v = (*o).v;
        self.moves = (((*o).moves) + (1));
        return &mut (*(self as *mut Counted_int_));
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
impl ConstructibleFromUnsafe<()> for HasCounted {
    unsafe fn constructor(&mut self, (): ()) {
        <Counted_int_ as ConstructibleFromUnsafe<()>>::constructor(&mut self.c, ());
        (&raw mut self.w).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for HasCounted {}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DestructibleUnsafe, SwappableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
pub struct CtorSeesThis {
    pub self_: *mut CtorSeesThis,
    pub id: i32,
}
impl CtorSeesThis {
    pub unsafe fn construct_1(&mut self, mut id: i32) {
        <CtorSeesThis as ConstructibleFromUnsafe<()>>::constructor(&mut *self, ());
        self.id = id;
    }
}
impl ConstructibleFromUnsafe<()> for CtorSeesThis {
    unsafe fn constructor(&mut self, (): ()) {
        (&raw mut self.self_).write((self as *mut CtorSeesThis));
        (&raw mut self.id).write(0);
    }
}
impl DefaultConstructibleUnsafe for CtorSeesThis {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CtorSeesThis {
    unsafe fn constructor(&mut self, (_a0,): (LvalueRefUnsafe<Const<CtorSeesThis>>,)) {
        let _a0 = (_a0.as_ptr() as *const CtorSeesThis);
        (&raw mut self.self_).write((self as *mut CtorSeesThis));
        (&raw mut self.id).write(0);
    }
}
impl CopyConstructibleUnsafe for CtorSeesThis {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for CtorSeesThis {
    unsafe fn constructor(&mut self, (_a0,): (RvalueRefUnsafe<CtorSeesThis>,)) {
        let _a0 = (_a0.as_ptr() as *mut CtorSeesThis);
        (&raw mut self.self_).write((self as *mut CtorSeesThis));
        (&raw mut self.id).write(0);
    }
}
impl MoveConstructibleUnsafe for CtorSeesThis {}
impl CopyAssignableUnsafe for CtorSeesThis {
    unsafe fn copy_assign(
        &mut self,
        _a0: LvalueRefUnsafe<Const<CtorSeesThis>>,
    ) -> *mut CtorSeesThis {
        let _a0 = (_a0.as_ptr() as *const CtorSeesThis);
        return &mut (*(self as *mut CtorSeesThis));
    }
}
impl MoveAssignableUnsafe for CtorSeesThis {
    unsafe fn move_assign(&mut self, _a0: RvalueRefUnsafe<CtorSeesThis>) -> *mut CtorSeesThis {
        let _a0 = (_a0.as_ptr() as *mut CtorSeesThis);
        return &mut (*(self as *mut CtorSeesThis));
    }
}
impl Default for CtorSeesThis {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CtorSeesThis = <CtorSeesThis>::zero_init();
                <CtorSeesThis as ConstructibleFromUnsafe<()>>::constructor(&mut __v, ());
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
pub struct HasCtorSeesThis {
    pub x: CtorSeesThis,
    pub v: Vec<i32>,
}
impl ConstructibleFromUnsafe<()> for HasCtorSeesThis {
    unsafe fn constructor(&mut self, (): ()) {
        <CtorSeesThis as ConstructibleFromUnsafe<()>>::constructor(&mut self.x, ());
        (&raw mut self.v).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for HasCtorSeesThis {}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct InitsCtorSeesThis {
    pub x: CtorSeesThis,
    pub y: CtorSeesThis,
}
impl ConstructibleFromUnsafe<()> for InitsCtorSeesThis {
    unsafe fn constructor(&mut self, (): ()) {
        CtorSeesThis::construct_1(&mut self.x, 1);
        CtorSeesThis::construct_1(&mut self.y, 2);
    }
}
impl DefaultConstructibleUnsafe for InitsCtorSeesThis {}
impl Default for InitsCtorSeesThis {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InitsCtorSeesThis = <InitsCtorSeesThis>::zero_init();
                <InitsCtorSeesThis as ConstructibleFromUnsafe<()>>::constructor(&mut __v, ());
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
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct OutOfLineDefaulted {
    pub x: CtorSeesThis,
    pub v: i32,
}
impl OutOfLineDefaulted {
    pub unsafe fn construct(&mut self) {
        <CtorSeesThis as ConstructibleFromUnsafe<()>>::constructor(&mut self.x, ());
        (&raw mut self.v).write(1);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for OutOfLineDefaulted {
    unsafe fn constructor(&mut self, (_a0,): (LvalueRefUnsafe<Const<OutOfLineDefaulted>>,)) {
        let _a0 = (_a0.as_ptr() as *const OutOfLineDefaulted);
        <CtorSeesThis as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<CtorSeesThis>>,)>>::constructor(&mut self.x, (LvalueRefUnsafe::bind(& ( * _a0 ) . x ),)) ;
        (&raw mut self.v).write((*_a0).v);
    }
}
impl CopyConstructibleUnsafe for OutOfLineDefaulted {}
impl ConstructibleFromUnsafe<()> for OutOfLineDefaulted {
    unsafe fn constructor(&mut self, (): ()) {
        unsafe {
            OutOfLineDefaulted::construct(&mut *self);
        }
    }
}
impl DefaultConstructibleUnsafe for OutOfLineDefaulted {}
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
impl ConstructibleFromUnsafe<()> for OutOfLineAssign {
    unsafe fn constructor(&mut self, (): ()) {
        <SeesThis as ConstructibleFromUnsafe<()>>::constructor(&mut self.s, ());
        (&raw mut self.v).write(1);
        (&raw mut self.w).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for OutOfLineAssign {}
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
    unsafe fn copy_assign(
        &mut self,
        _a0: LvalueRefUnsafe<Const<OutOfLineAssign>>,
    ) -> *mut OutOfLineAssign {
        let _a0 = (_a0.as_ptr() as *const OutOfLineAssign);
        (unsafe {
            let _arg0: *const SeesThis = &(*_a0).s;
            assign_unsafe!(self.s = *_arg0)
        });
        self.v = (*_a0).v;
        {
            self.w.copy_assign(LvalueRefUnsafe::bind(&(*_a0).w));
        };
        return &mut (*(self as *mut OutOfLineAssign));
    }
}
impl MoveAssignableUnsafe for OutOfLineAssign {
    unsafe fn move_assign(
        &mut self,
        _a0: RvalueRefUnsafe<OutOfLineAssign>,
    ) -> *mut OutOfLineAssign {
        let _a0 = (_a0.as_ptr() as *mut OutOfLineAssign);
        (unsafe {
            let _arg0: *mut SeesThis = &mut (*_a0).s;
            assign_unsafe!(self.s = RvalueRefUnsafe(*_arg0))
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
    object_unsafe!(a, Explicit(1));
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
    object_unsafe!(e, Explicit(2));
    object_unsafe!(f, Explicit(3));
    assign_unsafe!(e = b);
    assign_unsafe!(f = RvalueRefUnsafe(c));
    assert!((unsafe { same_0(&e, &b,) }) && (unsafe { same_0(&f, &c,) }));
    object_unsafe!(g, Explicit(4));
    assign_unsafe!(g = (*assign_unsafe!(e = f)));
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
    vec_.push_copied(&mut b);
    match ((&mut {
        let mut __v: Explicit = <Explicit>::zero_init();
        Explicit::construct(&mut __v, 9);
        __v
    } as *mut Explicit),)
    {
        (__tmp_0,) => vec_.push_moved(__tmp_0),
    };
    assert!(((vec_[(0_usize)].v) == (1)) && ((vec_[(1_usize)].v) == (9)));
    object_unsafe!(m, DefaultCopyUserMove(7));
    let mut m1: DefaultCopyUserMove = m;
    object_unsafe!(m2, DefaultCopyUserMove, RvalueRefUnsafe::bind(&mut m));
    assert!((((m1.v) == (7)) && ((m2.v) == (7))) && ((m.v) == (0)));
    object_unsafe!(m3, DefaultCopyUserMove(1));
    object_unsafe!(m4, DefaultCopyUserMove(1));
    assign_unsafe!(m3 = m1);
    assign_unsafe!(m4 = RvalueRefUnsafe(m1));
    assert!((((m3.v) == (7)) && ((m4.v) == (7))) && ((m1.v) == (0)));
    object_unsafe!(u, UserCopyDefaultMove(8));
    object_unsafe!(u1, UserCopyDefaultMove, LvalueRefUnsafe::bind(&u));
    object_unsafe!(u2, UserCopyDefaultMove, RvalueRefUnsafe::bind(&mut u));
    assert!((((u1.v) == (108)) && ((u2.v) == (8))) && ((u.v) == (8)));
    object_unsafe!(u3, UserCopyDefaultMove(1));
    object_unsafe!(u4, UserCopyDefaultMove(1));
    assign_unsafe!(u3 = u2);
    assign_unsafe!(u4 = RvalueRefUnsafe(u2));
    assert!(((u3.v) == (108)) && ((u4.v) == (8)));
    object_unsafe!(p, Buffer(3));
    object_unsafe!(q, Buffer, RvalueRefUnsafe::bind(&mut p));
    assert!(
        ((((q.n) == (3)) && ((q.data.len()) == (3_usize))) && ((q.data[(2_usize)]) == (3)))
            && (p.data.is_empty())
    );
    object_unsafe!(r, Buffer(1));
    assign_unsafe!(r = RvalueRefUnsafe(q));
    assert!(
        ((((r.n) == (3)) && ((r.data.len()) == (3_usize))) && ((r.arr[(1) as usize]) == (4)))
            && (q.data.is_empty())
    );
    assert!(
        (((r.rows.len()) == (1_usize)) && ((r.rows[(0_usize)].len()) == (3_usize)))
            && (q.rows.is_empty())
    );
    let mut bufs: Vec<Buffer> = Vec::new();
    bufs.push_moved(&mut r);
    {
        let mut __tmp_1 = {
            {
                let mut __v: Buffer = <Buffer>::zero_init();
                <Buffer as ConstructibleFromUnsafe<(RvalueRefUnsafe<Buffer>,)>>::constructor(
                    &mut __v,
                    (RvalueRefUnsafe::bind(&mut bufs[(0_usize)]),),
                );
                __v
            }
        };
        bufs.push_mut(__tmp_1)
    };
    assert!(
        (((bufs[(1_usize)].n) == (3)) && ((bufs[(1_usize)].data.len()) == (3_usize)))
            && (bufs[(0_usize)].data.is_empty())
    );
    object_unsafe!(o1, Owner);
    {
        let mut __tmp_2: i32 = 5;
        o1.data.push_moved(&mut __tmp_2)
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
    object_unsafe!(o2, Owner, RvalueRefUnsafe::bind(&mut o1));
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
    object_unsafe!(o3, Owner);
    assign_unsafe!(o3 = RvalueRefUnsafe(o2));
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
    object_unsafe!(c3, Copyable, RvalueRefUnsafe::bind(&mut c1));
    assert!(((c2.data.len()) == (2_usize)) && ((c3.data.len()) == (2_usize)));
    assert!(c1.data.is_empty());
    object_unsafe!(c4, Copyable);
    assign_unsafe!(c4 = RvalueRefUnsafe(c3));
    assert!(((c4.data[(1_usize)]) == (2)) && (c3.data.is_empty()));
    object_unsafe!(h1, Holder(4));
    {
        let _a0: *mut i32 = (Box::leak(Box::new(9)) as *mut i32);
        h1.p = if _a0.is_null() {
            None
        } else {
            Some(Box::from_raw(_a0))
        }
    };
    object_unsafe!(h2, Holder, RvalueRefUnsafe::bind(&mut h1));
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
    object_unsafe!(h3, Holder(1));
    assign_unsafe!(h3 = RvalueRefUnsafe(h2));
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
    object_unsafe!(t1, HasSeesThis);
    object_unsafe!(t2, HasSeesThis);
    object_unsafe!(t3, HasSeesThis);
    assign_unsafe!(t2 = RvalueRefUnsafe(t1));
    assert!(((t2.s.self_) == (&mut t2.s as *mut SeesThis)));
    assign_unsafe!(t3 = t2);
    assert!(((t3.s.self_) == (&mut t3.s as *mut SeesThis)));
    object_unsafe!(k1, HasCounted);
    object_unsafe!(k2, HasCounted, RvalueRefUnsafe::bind(&mut k1));
    assert!(((k2.c.moves) == (1)));
    object_unsafe!(k3, HasCounted);
    assign_unsafe!(k3 = RvalueRefUnsafe(k2));
    assert!(((k3.c.moves) == (2)));
    {
        object_unsafe!(d, CtorSeesThis);
        assert!(((d.self_) == (&mut d as *mut CtorSeesThis)));
        object_unsafe!(e, CtorSeesThis, LvalueRefUnsafe::bind(&d));
        assert!(((e.self_) == (&mut e as *mut CtorSeesThis)));
        object_unsafe!(f, CtorSeesThis::construct_1(3));
        assert!(((f.self_) == (&mut f as *mut CtorSeesThis)) && ((f.id) == (3)));
        object_unsafe!(h1, HasCtorSeesThis);
        assert!(((h1.x.self_) == (&mut h1.x as *mut CtorSeesThis)));
        object_unsafe!(h2, HasCtorSeesThis, LvalueRefUnsafe::bind(&h1));
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        object_unsafe!(h3, HasCtorSeesThis, RvalueRefUnsafe::bind(&mut h1));
        assert!(((h3.x.self_) == (&mut h3.x as *mut CtorSeesThis)));
        assign_unsafe!(h2 = RvalueRefUnsafe(h3));
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        assign_unsafe!(h2 = h1);
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        object_unsafe!(i, InitsCtorSeesThis);
        assert!(((i.x.self_) == (&mut i.x as *mut CtorSeesThis)) && ((i.x.id) == (1)));
        assert!(((i.y.self_) == (&mut i.y as *mut CtorSeesThis)) && ((i.y.id) == (2)));
        let mut p: *mut CtorSeesThis = {
            let __p: *mut CtorSeesThis = Box::leak(Box::new(<CtorSeesThis>::zero_init()));
            CtorSeesThis::construct_1(&mut *__p, 4);
            __p
        };
        assert!((((*p).self_) == (p)) && (((*p).id) == (4)));
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        object_unsafe!(o1, OutOfLineDefaulted());
        assert!(((o1.v) == (1)) && ((o1.x.self_) == (&mut o1.x as *mut CtorSeesThis)));
        o1.v = 2;
        object_unsafe!(o2, OutOfLineDefaulted, LvalueRefUnsafe::bind(&o1));
        assert!(((o2.v) == (2)) && ((o2.x.self_) == (&mut o2.x as *mut CtorSeesThis)));
        object_unsafe!(a1, OutOfLineAssign);
        object_unsafe!(a2, OutOfLineAssign);
        object_unsafe!(a3, OutOfLineAssign);
        a1.v = 3;
        {
            let mut __tmp_3: i32 = 4;
            a1.w.push_moved(&mut __tmp_3)
        };
        assign_unsafe!(a2 = a1);
        assert!((((a2.v) == (3)) && ((a2.w.len()) == (1_usize))) && ((a1.w.len()) == (1_usize)));
        assert!(((a2.s.self_) == (&mut a2.s as *mut SeesThis)));
        assign_unsafe!(a3 = RvalueRefUnsafe(a2));
        assert!(
            (((a3.v) == (3)) && ((a3.w.len()) == (1_usize)))
                && ((a3.s.self_) == (&mut a3.s as *mut SeesThis))
        );
        let r: *mut OutOfLineAssign = &mut (*assign_unsafe!(a1 = a3));
        assert!(((r) == (&mut a1 as *mut OutOfLineAssign)));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
