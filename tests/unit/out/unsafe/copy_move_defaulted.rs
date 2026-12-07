#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Inner {
    pub x: i32,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    CppRecord,
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
pub struct Explicit {
    pub v: i32,
    pub inner: Inner,
    pub arr: [i32; 2],
}
impl Explicit {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).inner).write(Inner { x: ((v) * (10)) });
        (&raw mut (*this).arr).write([v, ((v) + (1))]);
    }
}
impl Destructible for Explicit {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Implicit {
    pub v: i32,
    pub inner: Inner,
    pub arr: [i32; 2],
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, CppRecord, DefaultInitializable, Memberwise, CopyConstructible, Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRef<DefaultCopyUserMove >)]
pub struct DefaultCopyUserMove {
    pub v: i32,
}
impl DefaultCopyUserMove {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<DefaultCopyUserMove>) {
        let o = (o.as_ptr() as *mut DefaultCopyUserMove);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignable for DefaultCopyUserMove {
    unsafe fn move_assign(
        this: *mut Self,
        o: RvalueRef<DefaultCopyUserMove>,
    ) -> *mut DefaultCopyUserMove {
        let o = (o.as_ptr() as *mut DefaultCopyUserMove);
        (*this).v = (*o).v;
        (*o).v = 0;
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<UserCopyDefaultMove >>)]
pub struct UserCopyDefaultMove {
    pub v: i32,
}
impl UserCopyDefaultMove {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<UserCopyDefaultMove>>) {
        let o = (o.as_ptr() as *const UserCopyDefaultMove);
        (&raw mut (*this).v).write((((*o).v) + (100)));
    }
}
impl CopyAssignable for UserCopyDefaultMove {
    unsafe fn copy_assign(
        this: *mut Self,
        o: LvalueRef<Const<UserCopyDefaultMove>>,
    ) -> *mut UserCopyDefaultMove {
        let o = (o.as_ptr() as *const UserCopyDefaultMove);
        (*this).v = (((*o).v) + (100));
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
pub struct Buffer {
    pub data: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    pub rows: UnsafeCxxVector<
        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
    >,
    pub n: i32,
    pub arr: [i32; 2],
}
impl Buffer {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        (&raw mut (*this).data).write({
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(&raw mut __v, ((n as usize), (&mut n).bind()));
            __v
        });
        (&raw mut (*this).rows).write({
            let mut __v: UnsafeCxxVector<
                UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
            > = ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        });
        (&raw mut (*this).n).write(n);
        (&raw mut (*this).arr).write([n, ((n) + (1))]);
        UnsafeCxxVector::push_back(
            (&mut (*this).rows
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
            ((&mut (*this).data as *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>)
                .cast::<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>())
            .bind(),
        );
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
pub struct Owner {
    pub data: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    pub n: i32,
    pub arr: [i32; 2],
    pub p: Option<Box<i32>>,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Owner {
    fn default() -> Self {
        unsafe {
            Owner {
                data: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
                n: 0_i32,
                arr: [0_i32; 2],
                p: None,
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Copyable {
    pub data: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl Copyable {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Copyable {
    fn default() -> Self {
        unsafe {
            Copyable {
                data: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
pub struct Holder {
    pub inner: Inner,
    #[destroy]
    pub e: Explicit,
    pub p: Option<Box<i32>>,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).inner).write(Inner { x: v });
        Explicit::constructor_1(&raw mut (*this).e, v);
        (&raw mut (*this).p).write(None);
    }
}
pub unsafe fn same_0(a: *const Explicit, b: *const Explicit) -> bool {
    return (((((*a).v) == ((*b).v)) && (((*a).inner.x) == ((*b).inner.x)))
        && (((*a).arr[(0) as usize]) == ((*b).arr[(0) as usize])))
        && (((*a).arr[(1) as usize]) == ((*b).arr[(1) as usize]));
}
#[repr(C)]
#[derive(CppRecord, Destructible, Conversions)]
#[constructor(constructor_1)]
pub struct SeesThis {
    pub self_: *mut SeesThis,
}
impl SeesThis {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl CopyAssignable for SeesThis {
    unsafe fn copy_assign(this: *mut Self, _a0: LvalueRef<Const<SeesThis>>) -> *mut SeesThis {
        let _a0 = (_a0.as_ptr() as *const SeesThis);
        (*this).self_ = this;
        return &mut (*this);
    }
}
impl MoveAssignable for SeesThis {
    unsafe fn move_assign(this: *mut Self, _a0: RvalueRef<SeesThis>) -> *mut SeesThis {
        let _a0 = (_a0.as_ptr() as *mut SeesThis);
        (*this).self_ = this;
        return &mut (*this);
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[derive(Conversions)]
#[constructor(constructor_1)]
pub struct HasSeesThis {
    pub s: SeesThis,
    pub v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl HasSeesThis {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for HasSeesThis {
    fn default() -> Self {
        unsafe {
            HasSeesThis {
                s: <SeesThis>::default(),
                v: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Swappable, Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, RvalueRef<Counted_int_ >)]
pub struct Counted_int_ {
    pub v: i32,
    pub moves: i32,
}
impl Counted_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<Counted_int_>) {
        let o = (o.as_ptr() as *mut Counted_int_);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
    }
}
impl MoveAssignable for Counted_int_ {
    unsafe fn move_assign(this: *mut Self, o: RvalueRef<Counted_int_>) -> *mut Counted_int_ {
        let o = (o.as_ptr() as *mut Counted_int_);
        (*this).v = (*o).v;
        (*this).moves = (((*o).moves) + (1));
        return &mut (*this);
    }
}
impl Default for Counted_int_ {
    fn default() -> Self {
        unsafe { Counted_int_ { v: 0_i32, moves: 0 } }
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
pub struct HasCounted {
    pub c: Counted_int_,
    pub w: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl HasCounted {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for HasCounted {
    fn default() -> Self {
        unsafe {
            HasCounted {
                c: <Counted_int_>::default(),
                w: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Swappable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3, LvalueRef<Const<CtorSeesThis >>)]
#[constructor(constructor_4, RvalueRef<CtorSeesThis >)]
pub struct CtorSeesThis {
    pub self_: *mut CtorSeesThis,
    pub id: i32,
}
impl CtorSeesThis {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).self_).write(this);
        (&raw mut (*this).id).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut id: i32) {
        CtorSeesThis::constructor_1(this);
        (*this).id = id;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<CtorSeesThis>>) {
        let _a0 = (_a0.as_ptr() as *const CtorSeesThis);
        (&raw mut (*this).self_).write(this);
        (&raw mut (*this).id).write(0);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<CtorSeesThis>) {
        let _a0 = (_a0.as_ptr() as *mut CtorSeesThis);
        (&raw mut (*this).self_).write(this);
        (&raw mut (*this).id).write(0);
    }
}
impl CopyAssignable for CtorSeesThis {
    unsafe fn copy_assign(
        this: *mut Self,
        _a0: LvalueRef<Const<CtorSeesThis>>,
    ) -> *mut CtorSeesThis {
        let _a0 = (_a0.as_ptr() as *const CtorSeesThis);
        return &mut (*this);
    }
}
impl MoveAssignable for CtorSeesThis {
    unsafe fn move_assign(this: *mut Self, _a0: RvalueRef<CtorSeesThis>) -> *mut CtorSeesThis {
        let _a0 = (_a0.as_ptr() as *mut CtorSeesThis);
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct HasCtorSeesThis {
    pub x: CtorSeesThis,
    pub v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl HasCtorSeesThis {
    pub unsafe fn constructor_1(this: *mut Self) {
        CtorSeesThis::constructor_1(&raw mut (*this).x);
        (&raw mut (*this).v).write({
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        });
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct InitsCtorSeesThis {
    pub x: CtorSeesThis,
    pub y: CtorSeesThis,
}
impl InitsCtorSeesThis {
    pub unsafe fn constructor_1(this: *mut Self) {
        CtorSeesThis::constructor_2(&raw mut (*this).x, 1);
        CtorSeesThis::constructor_2(&raw mut (*this).y, 2);
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise, MoveConstructible, MoveAssignable, Swappable)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_2, LvalueRef<Const<OutOfLineDefaulted >>)]
pub struct OutOfLineDefaulted {
    pub x: CtorSeesThis,
    pub v: i32,
}
impl OutOfLineDefaulted {
    pub unsafe fn construct(this: *mut Self) {
        CtorSeesThis::constructor_1(&raw mut (*this).x);
        (&raw mut (*this).v).write(1);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<OutOfLineDefaulted>>) {
        let _a0 = (_a0.as_ptr() as *const OutOfLineDefaulted);
        CtorSeesThis::constructor_3(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        (&raw mut (*this).v).write((*_a0).v);
    }
}
impl Constructor<()> for OutOfLineDefaulted {
    unsafe fn constructor(this: *mut Self, _: ()) {
        OutOfLineDefaulted::construct(this);
    }
}
impl OutOfLineDefaulted {}
impl OutOfLineDefaulted {}
#[repr(C)]
#[derive(CppRecord, Destructible, Conversions)]
#[constructor(constructor_1)]
pub struct OutOfLineAssign {
    pub s: SeesThis,
    pub v: i32,
    pub w: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl OutOfLineAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for OutOfLineAssign {
    fn default() -> Self {
        unsafe {
            OutOfLineAssign {
                s: <SeesThis>::default(),
                v: 1,
                w: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
impl CopyAssignable for OutOfLineAssign {
    unsafe fn copy_assign(
        this: *mut Self,
        _a0: LvalueRef<Const<OutOfLineAssign>>,
    ) -> *mut OutOfLineAssign {
        let _a0 = (_a0.as_ptr() as *const OutOfLineAssign);
        ({
            let _arg0: *const SeesThis = &(*_a0).s;
            assign!((*this).s = *_arg0)
        });
        (*this).v = (*_a0).v;
        {
            CopyAssignable::copy_assign(
                (&mut (*this).w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                    .bind()
                    .as_ptr(),
                (&(*_a0).w).bind(),
            );
            &mut *(&mut (*this).w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                .bind()
                .as_ptr()
        };
        return &mut (*this);
    }
}
impl MoveAssignable for OutOfLineAssign {
    unsafe fn move_assign(
        this: *mut Self,
        _a0: RvalueRef<OutOfLineAssign>,
    ) -> *mut OutOfLineAssign {
        let _a0 = (_a0.as_ptr() as *mut OutOfLineAssign);
        ({
            let _arg0: *mut SeesThis = &mut (*_a0).s;
            assign!((*this).s = RvalueRef(*_arg0))
        });
        (*this).v = (*_a0).v;
        {
            MoveAssignable::move_assign(
                (&mut (*this).w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                    .bind()
                    .as_ptr(),
                (&mut (*_a0).w).bind(),
            );
            &mut *(&mut (*this).w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                .bind()
                .as_ptr()
        };
        return &mut (*this);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Explicit::constructor_1(1));
    let mut b: Explicit = a.clone();
    let _dtor_b = std::mem::DropGuard::new(&raw mut b, |__p| unsafe { Destructible::destroy(__p) });
    let mut c: Explicit = a.clone();
    let _dtor_c = std::mem::DropGuard::new(&raw mut c, |__p| unsafe { Destructible::destroy(__p) });
    let mut d: Explicit = a.clone();
    let _dtor_d = std::mem::DropGuard::new(&raw mut d, |__p| unsafe { Destructible::destroy(__p) });
    assert!(((same_0(&b, &a,)) && (same_0(&c, &a,))) && (same_0(&d, &a,)));
    object!(e, Explicit::constructor_1(2));
    object!(f, Explicit::constructor_1(3));
    assign!(e = b);
    assign!(f = RvalueRef(c));
    assert!((same_0(&e, &b,)) && (same_0(&f, &c,)));
    object!(g, Explicit::constructor_1(4));
    assign!(g = (*assign!(e = f)));
    assert!((same_0(&g, &f,)) && (same_0(&e, &f,)));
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
    let mut vec_: UnsafeCxxVector<Explicit, UnsafeCxxStdAllocator<Explicit>> = {
        let mut __v: UnsafeCxxVector<Explicit, UnsafeCxxStdAllocator<Explicit>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut vec_ as LvalueRef<UnsafeCxxVector<Explicit, UnsafeCxxStdAllocator<Explicit>>>).bind(),
        (&mut b).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut vec_ as LvalueRef<UnsafeCxxVector<Explicit, UnsafeCxxStdAllocator<Explicit>>>).bind(),
        (temporary!(Explicit::constructor_1(9))).bind(),
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut vec_ as LvalueRef<UnsafeCxxVector<Explicit, UnsafeCxxStdAllocator<Explicit>>>)
                .bind(),
            0_usize
        )
        .v) == (1))
            && ((*UnsafeCxxVector::element(
                (&mut vec_
                    as LvalueRef<UnsafeCxxVector<Explicit, UnsafeCxxStdAllocator<Explicit>>>)
                    .bind(),
                1_usize
            )
            .v) == (9))
    );
    object!(m, DefaultCopyUserMove::constructor_1(7));
    let mut m1: DefaultCopyUserMove = m;
    object!(
        m2,
        DefaultCopyUserMove::constructor_3(RvalueRef::bind(&mut m))
    );
    assert!((((m1.v) == (7)) && ((m2.v) == (7))) && ((m.v) == (0)));
    object!(m3, DefaultCopyUserMove::constructor_1(1));
    object!(m4, DefaultCopyUserMove::constructor_1(1));
    assign!(m3 = m1);
    assign!(m4 = RvalueRef(m1));
    assert!((((m3.v) == (7)) && ((m4.v) == (7))) && ((m1.v) == (0)));
    object!(u, UserCopyDefaultMove::constructor_1(8));
    object!(u1, UserCopyDefaultMove::constructor_2(LvalueRef::bind(&u)));
    object!(u2, UserCopyDefaultMove, |u2| {
        <UserCopyDefaultMove as MoveConstructible>::move_constructor(u2, RvalueRef::bind(&mut u))
    });
    assert!((((u1.v) == (108)) && ((u2.v) == (8))) && ((u.v) == (8)));
    object!(u3, UserCopyDefaultMove::constructor_1(1));
    object!(u4, UserCopyDefaultMove::constructor_1(1));
    assign!(u3 = u2);
    assign!(u4 = RvalueRef(u2));
    assert!(((u3.v) == (108)) && ((u4.v) == (8)));
    object!(p, Buffer::constructor_1(3));
    object!(q, Buffer, |q| {
        <Buffer as MoveConstructible>::move_constructor(q, RvalueRef::bind(&mut p))
    });
    assert!(
        ((((q.n) == (3))
            && ((UnsafeCxxVector::size(
                (&mut q.data as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            )) == (3_usize)))
            && ((*UnsafeCxxVector::element(
                (&mut q.data as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                2_usize
            )) == (3)))
            && (UnsafeCxxVector::empty(
                (&mut p.data as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            ))
    );
    object!(r, Buffer::constructor_1(1));
    assign!(r = RvalueRef(q));
    assert!(
        ((((r.n) == (3))
            && ((UnsafeCxxVector::size(
                (&mut r.data as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            )) == (3_usize)))
            && ((r.arr[(1) as usize]) == (4)))
            && (UnsafeCxxVector::empty(
                (&mut q.data as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            ))
    );
    assert!(
        (((UnsafeCxxVector::size(
            (&mut r.rows
                as LvalueRef<
                    Const<
                        UnsafeCxxVector<
                            UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                            UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                        >,
                    >,
                >)
                .bind()
        )) == (1_usize))
            && ((UnsafeCxxVector::size(
                (&mut *UnsafeCxxVector::element(
                    (&mut r.rows
                        as LvalueRef<
                            UnsafeCxxVector<
                                UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                                UnsafeCxxStdAllocator<
                                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                                >,
                            >,
                        >)
                        .bind(),
                    0_usize
                )
                    as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            )) == (3_usize)))
            && (UnsafeCxxVector::empty(
                (&mut q.rows
                    as LvalueRef<
                        Const<
                            UnsafeCxxVector<
                                UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                                UnsafeCxxStdAllocator<
                                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                                >,
                            >,
                        >,
                    >)
                    .bind()
            ))
    );
    let mut bufs: UnsafeCxxVector<Buffer, UnsafeCxxStdAllocator<Buffer>> = {
        let mut __v: UnsafeCxxVector<Buffer, UnsafeCxxStdAllocator<Buffer>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut bufs as LvalueRef<UnsafeCxxVector<Buffer, UnsafeCxxStdAllocator<Buffer>>>).bind(),
        (&mut r).bind(),
    );
    {
        let mut __init = {
            let mut __v: Buffer = ZeroInitialization::zero_init();
            <Buffer as MoveConstructible>::move_constructor(
                &raw mut __v,
                RvalueRef::bind(&mut *UnsafeCxxVector::element(
                    (&mut bufs
                        as LvalueRef<UnsafeCxxVector<Buffer, UnsafeCxxStdAllocator<Buffer>>>)
                        .bind(),
                    0_usize,
                )),
            );
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut bufs as LvalueRef<UnsafeCxxVector<Buffer, UnsafeCxxStdAllocator<Buffer>>>).bind(),
            (RvalueRef::<Buffer>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut bufs as LvalueRef<UnsafeCxxVector<Buffer, UnsafeCxxStdAllocator<Buffer>>>).bind(),
            1_usize
        )
        .n) == (3))
            && ((UnsafeCxxVector::size(
                (&mut *UnsafeCxxVector::element(
                    (&mut bufs
                        as LvalueRef<UnsafeCxxVector<Buffer, UnsafeCxxStdAllocator<Buffer>>>)
                        .bind(),
                    1_usize
                )
                .data
                    as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            )) == (3_usize)))
            && (UnsafeCxxVector::empty(
                (&mut *UnsafeCxxVector::element(
                    (&mut bufs
                        as LvalueRef<UnsafeCxxVector<Buffer, UnsafeCxxStdAllocator<Buffer>>>)
                        .bind(),
                    0_usize
                )
                .data
                    as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            ))
    );
    let mut o1: Owner = <Owner>::default();
    UnsafeCxxVector::push_back(
        (&mut o1.data as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 5).bind(),
    );
    o1.n = 5;
    o1.arr[(0) as usize] = 5;
    o1.arr[(1) as usize] = 6;
    {
        let mut __tmp_2 = { (Box::leak(Box::new(7)) as *mut i32) };
        o1.p = if __tmp_2.is_null() {
            None
        } else {
            Some(Box::from_raw(__tmp_2))
        }
    };
    object!(o2, Owner, |o2| {
        <Owner as MoveConstructible>::move_constructor(o2, RvalueRef::bind(&mut o1))
    });
    assert!(
        ((((o2.n) == (5))
            && ((UnsafeCxxVector::size(
                (&mut o2.data
                    as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            )) == (1_usize)))
            && ((o2.arr[(1) as usize]) == (6)))
            && ((*o2
                .p
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                == (7))
    );
    assert!(
        (UnsafeCxxVector::empty(
            (&mut o1.data as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind()
        )) && ((o1
            .p
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null())
    );
    let mut o3: Owner = <Owner>::default();
    assign!(o3 = RvalueRef(o2));
    assert!(
        ((((o3.n) == (5))
            && ((*UnsafeCxxVector::element(
                (&mut o3.data as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                    .bind(),
                0_usize
            )) == (5)))
            && ((o3.arr[(0) as usize]) == (5)))
            && ((*o3
                .p
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                == (7))
    );
    assert!(
        (UnsafeCxxVector::empty(
            (&mut o2.data as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind()
        )) && ((o2
            .p
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null())
    );
    let mut c1: Copyable = Copyable {
        data: {
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(
                &raw mut __v,
                (ParameterObject::bind(
                    (UnsafeCxxInitializerList::new([1, 2]))
                        .bind()
                        .as_const_ptr()
                        .cast_mut(),
                ),),
            );
            __v
        },
    };
    let mut c2: Copyable = c1.clone();
    object!(c3, Copyable, |c3| {
        <Copyable as MoveConstructible>::move_constructor(c3, RvalueRef::bind(&mut c1))
    });
    assert!(
        ((UnsafeCxxVector::size(
            (&mut c2.data as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind()
        )) == (2_usize))
            && ((UnsafeCxxVector::size(
                (&mut c3.data
                    as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            )) == (2_usize))
    );
    assert!(UnsafeCxxVector::empty(
        (&mut c1.data as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
    ));
    let mut c4: Copyable = <Copyable>::default();
    assign!(c4 = RvalueRef(c3));
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut c4.data as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (2))
            && (UnsafeCxxVector::empty(
                (&mut c3.data
                    as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            ))
    );
    object!(h1, Holder::constructor_1(4));
    {
        let mut __tmp_3 = { (Box::leak(Box::new(9)) as *mut i32) };
        h1.p = if __tmp_3.is_null() {
            None
        } else {
            Some(Box::from_raw(__tmp_3))
        }
    };
    object!(h2, Holder, |h2| {
        <Holder as MoveConstructible>::move_constructor(h2, RvalueRef::bind(&mut h1))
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
    object!(h3, Holder::constructor_1(1));
    assign!(h3 = RvalueRef(h2));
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
    let mut t1: HasSeesThis = <HasSeesThis>::default();
    let mut t2: HasSeesThis = <HasSeesThis>::default();
    let mut t3: HasSeesThis = <HasSeesThis>::default();
    assign!(t2 = RvalueRef(t1));
    assert!(((t2.s.self_) == (&mut t2.s as *mut SeesThis)));
    assign!(t3 = t2);
    assert!(((t3.s.self_) == (&mut t3.s as *mut SeesThis)));
    let mut k1: HasCounted = <HasCounted>::default();
    object!(k2, HasCounted, |k2| {
        <HasCounted as MoveConstructible>::move_constructor(k2, RvalueRef::bind(&mut k1))
    });
    assert!(((k2.c.moves) == (1)));
    let mut k3: HasCounted = <HasCounted>::default();
    assign!(k3 = RvalueRef(k2));
    assert!(((k3.c.moves) == (2)));
    {
        object!(d, CtorSeesThis::constructor_1());
        assert!(((d.self_) == (&mut d as *mut CtorSeesThis)));
        object!(e, CtorSeesThis::constructor_3(LvalueRef::bind(&d)));
        assert!(((e.self_) == (&mut e as *mut CtorSeesThis)));
        object!(f, CtorSeesThis::constructor_2(3));
        assert!(((f.self_) == (&mut f as *mut CtorSeesThis)) && ((f.id) == (3)));
        object!(h1, HasCtorSeesThis::constructor_1());
        assert!(((h1.x.self_) == (&mut h1.x as *mut CtorSeesThis)));
        object!(h2, HasCtorSeesThis, |h2| {
            <HasCtorSeesThis as CopyConstructible>::copy_constructor(h2, LvalueRef::bind(&h1))
        });
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        object!(h3, HasCtorSeesThis, |h3| {
            <HasCtorSeesThis as MoveConstructible>::move_constructor(h3, RvalueRef::bind(&mut h1))
        });
        assert!(((h3.x.self_) == (&mut h3.x as *mut CtorSeesThis)));
        assign!(h2 = RvalueRef(h3));
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        assign!(h2 = h1);
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        object!(i, InitsCtorSeesThis::constructor_1());
        assert!(((i.x.self_) == (&mut i.x as *mut CtorSeesThis)) && ((i.x.id) == (1)));
        assert!(((i.y.self_) == (&mut i.y as *mut CtorSeesThis)) && ((i.y.id) == (2)));
        let mut p: *mut CtorSeesThis = {
            let __p: *mut CtorSeesThis = Box::leak(Box::new(<CtorSeesThis>::zero_init()));
            CtorSeesThis::constructor_2(__p, 4);
            __p
        };
        assert!((((*p).self_) == (p)) && (((*p).id) == (4)));
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        object!(o1, OutOfLineDefaulted());
        assert!(((o1.v) == (1)) && ((o1.x.self_) == (&mut o1.x as *mut CtorSeesThis)));
        o1.v = 2;
        object!(o2, OutOfLineDefaulted::constructor_2(LvalueRef::bind(&o1)));
        assert!(((o2.v) == (2)) && ((o2.x.self_) == (&mut o2.x as *mut CtorSeesThis)));
        let mut a1: OutOfLineAssign = <OutOfLineAssign>::default();
        let mut a2: OutOfLineAssign = <OutOfLineAssign>::default();
        let mut a3: OutOfLineAssign = <OutOfLineAssign>::default();
        a1.v = 3;
        UnsafeCxxVector::push_back(
            (&mut a1.w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            (&mut 4).bind(),
        );
        assign!(a2 = a1);
        assert!(
            (((a2.v) == (3))
                && ((UnsafeCxxVector::size(
                    (&mut a2.w
                        as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                        .bind()
                )) == (1_usize)))
                && ((UnsafeCxxVector::size(
                    (&mut a1.w
                        as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                        .bind()
                )) == (1_usize))
        );
        assert!(((a2.s.self_) == (&mut a2.s as *mut SeesThis)));
        assign!(a3 = RvalueRef(a2));
        assert!(
            (((a3.v) == (3))
                && ((UnsafeCxxVector::size(
                    (&mut a3.w
                        as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                        .bind()
                )) == (1_usize)))
                && ((a3.s.self_) == (&mut a3.s as *mut SeesThis))
        );
        let r: *mut OutOfLineAssign = &mut (*assign!(a1 = a3));
        assert!(((r) == (&mut a1 as *mut OutOfLineAssign)));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
