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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Inner {
    pub x: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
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
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Explicit);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Implicit {
    pub v: i32,
    pub inner: Inner,
    pub arr: [i32; 2],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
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
        this: LvalueRef<Self>,
        o: RvalueRef<DefaultCopyUserMove>,
    ) -> LvalueRef<DefaultCopyUserMove> {
        let this = (this.as_ptr() as *mut DefaultCopyUserMove);
        let o = (o.as_ptr() as *mut DefaultCopyUserMove);
        (*this).v = (*o).v;
        (*o).v = 0;
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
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
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<UserCopyDefaultMove>) {
        let _a0 = (_a0.as_ptr() as *mut UserCopyDefaultMove);
        (&raw mut (*this).v).write((*_a0).v);
    }
}
impl CopyAssignable for UserCopyDefaultMove {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<UserCopyDefaultMove>>,
    ) -> LvalueRef<UserCopyDefaultMove> {
        let this = (this.as_ptr() as *mut UserCopyDefaultMove);
        let o = (o.as_ptr() as *const UserCopyDefaultMove);
        (*this).v = (((*o).v) + (100));
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Buffer {
    pub data: CxxVector<i32>,
    pub rows: CxxVector<CxxVector<i32>>,
    pub n: i32,
    pub arr: [i32; 2],
}
impl Buffer {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        Constructor::construct(
            (&raw mut (*this).data),
            ((n as usize), (&mut n).bind_lvalue_const()),
        );
        Constructor::construct((&raw mut (*this).rows), ());
        (&raw mut (*this).n).write(n);
        (&raw mut (*this).arr).write([n, ((n) + (1))]);
        CxxVector::push_back(
            (&mut (*this).rows).bind_lvalue(),
            (&mut (*this).data).bind_lvalue_const(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Buffer>) {
        let _a0 = (_a0.as_ptr() as *mut Buffer);
        Constructor::construct((&raw mut (*this).data), ((&mut (*_a0).data).bind_rvalue(),));
        Constructor::construct((&raw mut (*this).rows), ((&mut (*_a0).rows).bind_rvalue(),));
        (&raw mut (*this).n).write((*_a0).n);
        (&raw mut (*this).arr).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            (*_a0).arr[(__i)]
        }));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Owner {
    pub data: CxxVector<i32>,
    pub n: i32,
    pub arr: [i32; 2],
    pub p: Option<Box<i32>>,
}
impl Owner {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Owner>) {
        let _a0 = (_a0.as_ptr() as *mut Owner);
        Constructor::construct((&raw mut (*this).data), ((&mut (*_a0).data).bind_rvalue(),));
        (&raw mut (*this).n).write((*_a0).n);
        (&raw mut (*this).arr).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            (*_a0).arr[(__i)]
        }));
        (&raw mut (*this).p).write(((*_a0).p).take());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).data), ());
        (&raw mut (*this).n).write(0_i32);
        (&raw mut (*this).arr).write([0_i32; 2]);
        (&raw mut (*this).p).write(None);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Copyable {
    pub data: CxxVector<i32>,
}
impl Copyable {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Copyable>) {
        let _a0 = (_a0.as_ptr() as *mut Copyable);
        Constructor::construct((&raw mut (*this).data), ((&mut (*_a0).data).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).data), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Holder {
    pub inner: Inner,
    pub e: Explicit,
    pub p: Option<Box<i32>>,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).inner).write(Inner { x: v });
        Explicit::constructor_1(&raw mut (*this).e, v);
        (&raw mut (*this).p).write(None);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = (_a0.as_ptr() as *mut Holder);
        (&raw mut (*this).inner).write((*_a0).inner);
        (&raw mut (*this).e).write((*_a0).e.clone());
        (&raw mut (*this).p).write(((*_a0).p).take());
    }
}
pub unsafe fn same_0(a: LvalueRef<Const<Explicit>>, b: LvalueRef<Const<Explicit>>) -> bool {
    let a = (a.as_ptr() as *const Explicit);
    let b = (b.as_ptr() as *const Explicit);
    return (((((*a).v) == ((*b).v)) && (((*a).inner.x) == ((*b).inner.x)))
        && (((*a).arr[(0) as usize]) == ((*b).arr[(0) as usize])))
        && (((*a).arr[(1) as usize]) == ((*b).arr[(1) as usize]));
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct SeesThis {
    pub self_: *mut SeesThis,
}
impl SeesThis {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl CopyAssignable for SeesThis {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<SeesThis>>,
    ) -> LvalueRef<SeesThis> {
        let this = (this.as_ptr() as *mut SeesThis);
        let _a0 = (_a0.as_ptr() as *const SeesThis);
        (*this).self_ = this;
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for SeesThis {
    unsafe fn move_assign(this: LvalueRef<Self>, _a0: RvalueRef<SeesThis>) -> LvalueRef<SeesThis> {
        let this = (this.as_ptr() as *mut SeesThis);
        let _a0 = (_a0.as_ptr() as *mut SeesThis);
        (*this).self_ = this;
        return LvalueRef::bind(&mut (*this));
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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct HasSeesThis {
    pub s: SeesThis,
    pub v: CxxVector<i32>,
}
impl HasSeesThis {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(<SeesThis>::default());
        Constructor::construct((&raw mut (*this).v), ());
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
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
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<Counted_int_>,
    ) -> LvalueRef<Counted_int_> {
        let this = (this.as_ptr() as *mut Counted_int_);
        let o = (o.as_ptr() as *mut Counted_int_);
        (*this).v = (*o).v;
        (*this).moves = (((*o).moves) + (1));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for Counted_int_ {
    fn default() -> Self {
        unsafe { Counted_int_ { v: 0_i32, moves: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct HasCounted {
    pub c: Counted_int_,
    pub w: CxxVector<i32>,
}
impl HasCounted {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<HasCounted>) {
        let _a0 = (_a0.as_ptr() as *mut HasCounted);
        Counted_int_::constructor_2(&raw mut (*this).c, RvalueRef::bind(&mut (*_a0).c));
        Constructor::construct((&raw mut (*this).w), ((&mut (*_a0).w).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).c).write(<Counted_int_>::default());
        Constructor::construct((&raw mut (*this).w), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<CtorSeesThis>>,
    ) -> LvalueRef<CtorSeesThis> {
        let this = (this.as_ptr() as *mut CtorSeesThis);
        let _a0 = (_a0.as_ptr() as *const CtorSeesThis);
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for CtorSeesThis {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        _a0: RvalueRef<CtorSeesThis>,
    ) -> LvalueRef<CtorSeesThis> {
        let this = (this.as_ptr() as *mut CtorSeesThis);
        let _a0 = (_a0.as_ptr() as *mut CtorSeesThis);
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct HasCtorSeesThis {
    pub x: CtorSeesThis,
    pub v: CxxVector<i32>,
}
impl HasCtorSeesThis {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<HasCtorSeesThis>>) {
        let _a0 = (_a0.as_ptr() as *const HasCtorSeesThis);
        CtorSeesThis::constructor_3(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        Constructor::construct((&raw mut (*this).v), ((&(*_a0).v).bind_lvalue_const(),));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<HasCtorSeesThis>) {
        let _a0 = (_a0.as_ptr() as *mut HasCtorSeesThis);
        CtorSeesThis::constructor_4(&raw mut (*this).x, RvalueRef::bind(&mut (*_a0).x));
        Constructor::construct((&raw mut (*this).v), ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        CtorSeesThis::constructor_1(&raw mut (*this).x);
        Constructor::construct((&raw mut (*this).v), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct InitsCtorSeesThis {
    pub x: CtorSeesThis,
    pub y: CtorSeesThis,
}
impl InitsCtorSeesThis {
    pub unsafe fn constructor_1(this: *mut Self) {
        CtorSeesThis::constructor_2(&raw mut (*this).x, 1);
        CtorSeesThis::constructor_2(&raw mut (*this).y, 2);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<InitsCtorSeesThis>>) {
        let _a0 = (_a0.as_ptr() as *const InitsCtorSeesThis);
        CtorSeesThis::constructor_3(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        CtorSeesThis::constructor_3(&raw mut (*this).y, LvalueRef::bind(&(*_a0).y));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<InitsCtorSeesThis>) {
        let _a0 = (_a0.as_ptr() as *mut InitsCtorSeesThis);
        CtorSeesThis::constructor_4(&raw mut (*this).x, RvalueRef::bind(&mut (*_a0).x));
        CtorSeesThis::constructor_4(&raw mut (*this).y, RvalueRef::bind(&mut (*_a0).y));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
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
impl OutOfLineDefaulted {}
impl OutOfLineDefaulted {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct OutOfLineAssign {
    pub s: SeesThis,
    pub v: i32,
    pub w: CxxVector<i32>,
}
impl OutOfLineAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(<SeesThis>::default());
        (&raw mut (*this).v).write(1);
        Constructor::construct((&raw mut (*this).w), ());
    }
}
impl CopyAssignable for OutOfLineAssign {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<OutOfLineAssign>>,
    ) -> LvalueRef<OutOfLineAssign> {
        let this = (this.as_ptr() as *mut OutOfLineAssign);
        let _a0 = (_a0.as_ptr() as *const OutOfLineAssign);
        ({
            let _arg0: *const SeesThis = &(*_a0).s;
            assign!((*this).s = *_arg0)
        });
        (*this).v = (*_a0).v;
        CopyAssignable::copy_assign(
            (&mut (*this).w).bind_lvalue(),
            (&(*_a0).w).bind_lvalue_const(),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for OutOfLineAssign {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        _a0: RvalueRef<OutOfLineAssign>,
    ) -> LvalueRef<OutOfLineAssign> {
        let this = (this.as_ptr() as *mut OutOfLineAssign);
        let _a0 = (_a0.as_ptr() as *mut OutOfLineAssign);
        ({
            let _arg0: *mut SeesThis = &mut (*_a0).s;
            assign!((*this).s = RvalueRef(*_arg0))
        });
        (*this).v = (*_a0).v;
        MoveAssignable::move_assign(
            (&mut (*this).w).bind_lvalue(),
            (&mut (*_a0).w).bind_rvalue(),
        );
        return LvalueRef::bind(&mut (*this));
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
    let _dtor_b = std::mem::DropGuard::new(&raw mut b, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut c: Explicit = a.clone();
    let _dtor_c = std::mem::DropGuard::new(&raw mut c, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut d: Explicit = a.clone();
    let _dtor_d = std::mem::DropGuard::new(&raw mut d, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        (((same_0(LvalueRef::bind(&b), LvalueRef::bind(&a),))
            && (same_0(LvalueRef::bind(&c), LvalueRef::bind(&a),)))
            && (same_0(LvalueRef::bind(&d), LvalueRef::bind(&a),)))
    );
    object!(e, Explicit::constructor_1(2));
    object!(f, Explicit::constructor_1(3));
    assign!(e = b);
    assign!(f = RvalueRef(c));
    assert!(
        ((same_0(LvalueRef::bind(&e), LvalueRef::bind(&b),))
            && (same_0(LvalueRef::bind(&f), LvalueRef::bind(&c),)))
    );
    object!(g, Explicit::constructor_1(4));
    assign!(g = (*((assign!(e = f)).as_ptr() as *mut Explicit)));
    assert!(
        ((same_0(LvalueRef::bind(&g), LvalueRef::bind(&f),))
            && (same_0(LvalueRef::bind(&e), LvalueRef::bind(&f),)))
    );
    let mut i: Implicit = Implicit {
        v: 5,
        inner: Inner { x: 50 },
        arr: [5, 6],
    };
    let mut j: Implicit = i;
    let mut k: Implicit = i;
    assert!(((((j.v) == (5)) && ((j.inner.x) == (50))) && ((j.arr[(1) as usize]) == (6))));
    assert!((((i.v) == (5)) && ((k.v) == (5))));
    let mut l: Implicit = Implicit {
        v: 0,
        inner: Inner { x: 0 },
        arr: [0, 0],
    };
    l = j;
    assert!(((((l.v) == (5)) && ((l.inner.x) == (50))) && ((l.arr[(0) as usize]) == (5))));
    object!(vec_, (CxxVector<Explicit>), |vec_| Constructor::construct(
        (vec_),
        ()
    ));
    CxxVector::push_back((&mut vec_).bind_lvalue(), (&mut b).bind_lvalue_const());
    {
        temporary!(__tmp_0: Explicit = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut vec_).bind_lvalue(),
            (temporary!(__tmp_0, Explicit::constructor_1(&raw mut __tmp_0, 9))).bind_rvalue(),
        )
    };
    assert!(
        ((((*((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Explicit))
            .v)
            == (1))
            && (((*((CxxVector::element((&mut vec_).bind_lvalue(), (1_usize))).as_ptr()
                as *mut Explicit))
                .v)
                == (9)))
    );
    object!(m, DefaultCopyUserMove::constructor_1(7));
    let mut m1: DefaultCopyUserMove = m;
    object!(
        m2,
        DefaultCopyUserMove::constructor_3(RvalueRef::bind(&mut m))
    );
    assert!(((((m1.v) == (7)) && ((m2.v) == (7))) && ((m.v) == (0))));
    object!(m3, DefaultCopyUserMove::constructor_1(1));
    object!(m4, DefaultCopyUserMove::constructor_1(1));
    assign!(m3 = m1);
    assign!(m4 = RvalueRef(m1));
    assert!(((((m3.v) == (7)) && ((m4.v) == (7))) && ((m1.v) == (0))));
    object!(u, UserCopyDefaultMove::constructor_1(8));
    object!(u1, UserCopyDefaultMove::constructor_2(LvalueRef::bind(&u)));
    object!(
        u2,
        UserCopyDefaultMove::constructor_3(RvalueRef::bind(&mut u))
    );
    assert!(((((u1.v) == (108)) && ((u2.v) == (8))) && ((u.v) == (8))));
    object!(u3, UserCopyDefaultMove::constructor_1(1));
    object!(u4, UserCopyDefaultMove::constructor_1(1));
    assign!(u3 = u2);
    assign!(u4 = RvalueRef(u2));
    assert!((((u3.v) == (108)) && ((u4.v) == (8))));
    object!(p, Buffer::constructor_1(3));
    object!(q, Buffer::constructor_3(RvalueRef::bind(&mut p)));
    assert!(
        (((((q.n) == (3)) && ((CxxVector::size((&mut q.data).bind_lvalue_const())) == (3_usize)))
            && ((CxxVector::element((&mut q.data).bind_lvalue(), (2_usize)).read()) == (3)))
            && (CxxVector::empty((&mut p.data).bind_lvalue_const())))
    );
    object!(r, Buffer::constructor_1(1));
    assign!(r = RvalueRef(q));
    assert!(
        (((((r.n) == (3)) && ((CxxVector::size((&mut r.data).bind_lvalue_const())) == (3_usize)))
            && ((r.arr[(1) as usize]) == (4)))
            && (CxxVector::empty((&mut q.data).bind_lvalue_const())))
    );
    assert!(
        ((((CxxVector::size((&mut r.rows).bind_lvalue_const())) == (1_usize))
            && ((CxxVector::size(
                ((CxxVector::element((&mut r.rows).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut CxxVector<i32>)
                    .bind_lvalue_const()
            )) == (3_usize)))
            && (CxxVector::empty((&mut q.rows).bind_lvalue_const())))
    );
    object!(bufs, (CxxVector<Buffer>), |bufs| Constructor::construct(
        (bufs),
        ()
    ));
    CxxVector::push_back_rvalue((&mut bufs).bind_lvalue(), (&mut r).bind_rvalue());
    {
        let mut __init: Buffer = {
            let mut __v: Buffer = ZeroInitialization::zero_init();
            Buffer::constructor_3(
                &raw mut __v,
                RvalueRef::bind(
                    &mut (*((CxxVector::element((&mut bufs).bind_lvalue(), (0_usize))).as_ptr()
                        as *mut Buffer)),
                ),
            );
            __v
        };
        let __elem = CxxVector::emplace_back(
            (&mut bufs).bind_lvalue(),
            (RvalueRef::<Buffer>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    assert!(
        (((((*((CxxVector::element((&mut bufs).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Buffer))
            .n)
            == (3))
            && ((CxxVector::size(
                (&mut (*((CxxVector::element((&mut bufs).bind_lvalue(), (1_usize))).as_ptr()
                    as *mut Buffer))
                    .data)
                    .bind_lvalue_const()
            )) == (3_usize)))
            && (CxxVector::empty(
                (&mut (*((CxxVector::element((&mut bufs).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut Buffer))
                    .data)
                    .bind_lvalue_const()
            )))
    );
    object!(o1, Owner::constructor_1());
    CxxVector::push_back_rvalue((&mut o1.data).bind_lvalue(), (&mut (5)).bind_rvalue());
    o1.n = 5;
    o1.arr[(0) as usize] = 5;
    o1.arr[(1) as usize] = 6;
    {
        let mut __tmp_1 = { (Box::leak(Box::new(7)) as *mut i32) };
        (o1.p) = if (__tmp_1).is_null() {
            None
        } else {
            Some(Box::from_raw((__tmp_1)))
        }
    };
    object!(o2, Owner::constructor_3(RvalueRef::bind(&mut o1)));
    assert!(
        (((((o2.n) == (5))
            && ((CxxVector::size((&mut o2.data).bind_lvalue_const())) == (1_usize)))
            && ((o2.arr[(1) as usize]) == (6)))
            && (((o2.p)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
                .bind_lvalue()
                .read())
                == (7)))
    );
    assert!(
        ((CxxVector::empty((&mut o1.data).bind_lvalue_const()))
            && (((o1.p)
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null()))
    );
    object!(o3, Owner::constructor_1());
    assign!(o3 = RvalueRef(o2));
    assert!(
        (((((o3.n) == (5))
            && ((CxxVector::element((&mut o3.data).bind_lvalue(), (0_usize)).read()) == (5)))
            && ((o3.arr[(0) as usize]) == (5)))
            && (((o3.p)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
                .bind_lvalue()
                .read())
                == (7)))
    );
    assert!(
        ((CxxVector::empty((&mut o2.data).bind_lvalue_const()))
            && (((o2.p)
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null()))
    );
    object!(c1, (Copyable), |c1| {
        Constructor::construct(
            (&raw mut (*c1).data),
            (
                (&mut (CxxInitializerList::new((&mut ([1, 2]) as *const i32), 2)))
                    .bind_parameter_object(),
            ),
        );
    });
    let mut c2: Copyable = c1.clone();
    let _dtor_c2 = std::mem::DropGuard::new(&raw mut c2, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    object!(c3, Copyable::constructor_3(RvalueRef::bind(&mut c1)));
    assert!(
        (((CxxVector::size((&mut c2.data).bind_lvalue_const())) == (2_usize))
            && ((CxxVector::size((&mut c3.data).bind_lvalue_const())) == (2_usize)))
    );
    assert!((CxxVector::empty((&mut c1.data).bind_lvalue_const())));
    object!(c4, Copyable::constructor_1());
    assign!(c4 = RvalueRef(c3));
    assert!(
        (((CxxVector::element((&mut c4.data).bind_lvalue(), (1_usize)).read()) == (2))
            && (CxxVector::empty((&mut c3.data).bind_lvalue_const())))
    );
    object!(h1, Holder::constructor_1(4));
    {
        let mut __tmp_2 = { (Box::leak(Box::new(9)) as *mut i32) };
        (h1.p) = if (__tmp_2).is_null() {
            None
        } else {
            Some(Box::from_raw((__tmp_2)))
        }
    };
    object!(h2, Holder::constructor_4(RvalueRef::bind(&mut h1)));
    assert!(
        (((((h2.inner.x) == (4)) && ((h2.e.v) == (4)))
            && (((h2.p)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
                .bind_lvalue()
                .read())
                == (9)))
            && (((h1.p)
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null()))
    );
    object!(h3, Holder::constructor_1(1));
    assign!(h3 = RvalueRef(h2));
    assert!(
        (((((h3.inner.x) == (4)) && ((h3.e.arr[(1) as usize]) == (5)))
            && (((h3.p)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
                .bind_lvalue()
                .read())
                == (9)))
            && (((h2.p)
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null()))
    );
    object!(t1, HasSeesThis::constructor_1());
    object!(t2, HasSeesThis::constructor_1());
    object!(t3, HasSeesThis::constructor_1());
    assign!(t2 = RvalueRef(t1));
    assert!(((t2.s.self_) == (&mut t2.s as *mut SeesThis)));
    assign!(t3 = t2);
    assert!(((t3.s.self_) == (&mut t3.s as *mut SeesThis)));
    object!(k1, HasCounted::constructor_1());
    object!(k2, HasCounted::constructor_3(RvalueRef::bind(&mut k1)));
    assert!(((k2.c.moves) == (1)));
    object!(k3, HasCounted::constructor_1());
    assign!(k3 = RvalueRef(k2));
    assert!(((k3.c.moves) == (2)));
    {
        object!(d, CtorSeesThis::constructor_1());
        assert!(((d.self_) == (&mut d as *mut CtorSeesThis)));
        object!(e, CtorSeesThis::constructor_3(LvalueRef::bind(&d)));
        assert!(((e.self_) == (&mut e as *mut CtorSeesThis)));
        object!(f, CtorSeesThis::constructor_2(3));
        assert!((((f.self_) == (&mut f as *mut CtorSeesThis)) && ((f.id) == (3))));
        object!(h1, HasCtorSeesThis::constructor_1());
        assert!(((h1.x.self_) == (&mut h1.x as *mut CtorSeesThis)));
        object!(h2, HasCtorSeesThis::constructor_2(LvalueRef::bind(&h1)));
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        object!(h3, HasCtorSeesThis::constructor_3(RvalueRef::bind(&mut h1)));
        assert!(((h3.x.self_) == (&mut h3.x as *mut CtorSeesThis)));
        assign!(h2 = RvalueRef(h3));
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        assign!(h2 = h1);
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        object!(i, InitsCtorSeesThis::constructor_1());
        assert!((((i.x.self_) == (&mut i.x as *mut CtorSeesThis)) && ((i.x.id) == (1))));
        assert!((((i.y.self_) == (&mut i.y as *mut CtorSeesThis)) && ((i.y.id) == (2))));
        let mut p: *mut CtorSeesThis = {
            let __p: *mut CtorSeesThis = Box::leak(Box::new(<CtorSeesThis>::zero_init()));
            CtorSeesThis::constructor_2(__p, 4);
            __p
        };
        assert!(((((*p).self_) == (p)) && (((*p).id) == (4))));
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        object!(o1, OutOfLineDefaulted());
        assert!((((o1.v) == (1)) && ((o1.x.self_) == (&mut o1.x as *mut CtorSeesThis))));
        o1.v = 2;
        object!(o2, OutOfLineDefaulted::constructor_2(LvalueRef::bind(&o1)));
        assert!((((o2.v) == (2)) && ((o2.x.self_) == (&mut o2.x as *mut CtorSeesThis))));
        object!(a1, OutOfLineAssign::constructor_1());
        object!(a2, OutOfLineAssign::constructor_1());
        object!(a3, OutOfLineAssign::constructor_1());
        a1.v = 3;
        CxxVector::push_back_rvalue((&mut a1.w).bind_lvalue(), (&mut (4)).bind_rvalue());
        assign!(a2 = a1);
        assert!(
            ((((a2.v) == (3))
                && ((CxxVector::size((&mut a2.w).bind_lvalue_const())) == (1_usize)))
                && ((CxxVector::size((&mut a1.w).bind_lvalue_const())) == (1_usize)))
        );
        assert!(((a2.s.self_) == (&mut a2.s as *mut SeesThis)));
        assign!(a3 = RvalueRef(a2));
        assert!(
            ((((a3.v) == (3))
                && ((CxxVector::size((&mut a3.w).bind_lvalue_const())) == (1_usize)))
                && ((a3.s.self_) == (&mut a3.s as *mut SeesThis)))
        );
        let r: *mut OutOfLineAssign = &mut (*((assign!(a1 = a3)).as_ptr() as *mut OutOfLineAssign));
        assert!(((r) == (&mut a1 as *mut OutOfLineAssign)));
    }
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Explicit {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Explicit {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Buffer {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Buffer::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
