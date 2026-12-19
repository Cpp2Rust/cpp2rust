#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut assigns_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct Partial {
    pub v: i32,
    pub keep: i32,
}
impl Partial {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32, mut keep: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).keep).write(keep);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Partial>>) {
        let o = (o.as_ptr() as *const Partial);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).keep).write((*o).keep);
    }
}
impl CopyAssignable for Partial {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Partial>>,
    ) -> LvalueRef<Partial> {
        let this = (this.as_ptr() as *mut Partial);
        let o = (o.as_ptr() as *const Partial);
        if (((this).cast_const()) == (o)) {
            return LvalueRef::bind(&mut (*this));
        }
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct NonConstAssign {
    pub mark: i32,
}
impl NonConstAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        o: LvalueRef<NonConstAssign>,
    ) -> LvalueRef<NonConstAssign> {
        let this = (this.as_ptr() as *mut NonConstAssign);
        let o = (o.as_ptr() as *mut NonConstAssign);
        (*this).mark = (((*o).mark) + (1));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<NonConstAssign>>,
    ) -> LvalueRef<NonConstAssign> {
        let this = (this.as_ptr() as *mut NonConstAssign);
        let o = (o.as_ptr() as *const NonConstAssign);
        (*this).mark = (((*o).mark) + (10));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for NonConstAssign {
    fn default() -> Self {
        unsafe { NonConstAssign { mark: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct RefQualified {
    pub mark: i32,
}
impl RefQualified {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl CopyAssignable for RefQualified {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<RefQualified>>,
    ) -> LvalueRef<RefQualified> {
        let this = (this.as_ptr() as *mut RefQualified);
        let o = (o.as_ptr() as *const RefQualified);
        (*this).mark = (((*o).mark) + (1));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for RefQualified {
    fn default() -> Self {
        unsafe { RefQualified { mark: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Holder {
    pub p: Partial,
    pub arr: [Partial; 2],
}
impl Holder {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Holder>>) {
        let _a0 = (_a0.as_ptr() as *const Holder);
        Partial::constructor_2(&raw mut (*this).p, LvalueRef::bind(&(*_a0).p));
        for __tmp_0 in 0..2 {
            Partial::constructor_2(
                &raw mut (*&raw mut (*this).arr)[__tmp_0],
                LvalueRef::bind(&(*_a0).arr[(__tmp_0)]),
            );
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = (_a0.as_ptr() as *mut Holder);
        Partial::constructor_2(&raw mut (*this).p, LvalueRef::bind(&(*_a0).p));
        for __tmp_1 in 0..2 {
            Partial::constructor_2(
                &raw mut (*&raw mut (*this).arr)[__tmp_1],
                LvalueRef::bind(&(*_a0).arr[(__tmp_1)]),
            );
        }
    }
}
pub static mut copies_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct CopyCounted {
    pub v: i32,
}
impl CopyCounted {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<CopyCounted>>) {
        let o = (o.as_ptr() as *const CopyCounted);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct HasCopyCounted {
    pub c: CopyCounted,
    pub arr: [CopyCounted; 2],
}
impl HasCopyCounted {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<HasCopyCounted>>) {
        let _a0 = (_a0.as_ptr() as *const HasCopyCounted);
        CopyCounted::constructor_2(&raw mut (*this).c, LvalueRef::bind(&(*_a0).c));
        for __tmp_2 in 0..2 {
            CopyCounted::constructor_2(
                &raw mut (*&raw mut (*this).arr)[__tmp_2],
                LvalueRef::bind(&(*_a0).arr[(__tmp_2)]),
            );
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<HasCopyCounted>) {
        let _a0 = (_a0.as_ptr() as *mut HasCopyCounted);
        CopyCounted::constructor_2(&raw mut (*this).c, LvalueRef::bind(&(*_a0).c));
        for __tmp_3 in 0..2 {
            CopyCounted::constructor_2(
                &raw mut (*&raw mut (*this).arr)[__tmp_3],
                LvalueRef::bind(&(*_a0).arr[(__tmp_3)]),
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, MoveAssignable)]
pub struct ExplicitOperatorCall {
    pub w: CxxVector<i32>,
}
impl ExplicitOperatorCall {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).w), ());
    }
}
impl CopyAssignable for ExplicitOperatorCall {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<ExplicitOperatorCall>>,
    ) -> LvalueRef<ExplicitOperatorCall> {
        let this = (this.as_ptr() as *mut ExplicitOperatorCall);
        let o = (o.as_ptr() as *const ExplicitOperatorCall);
        &mut *CopyAssignable::copy_assign(
            (&mut (*this).w).bind_lvalue(),
            (&(*o).w).bind_lvalue_const(),
        )
        .as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
}
pub static mut swap_copies_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Swapped {
    pub v: i32,
}
impl Swapped {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Swapped>>) {
        let o = (o.as_ptr() as *const Swapped);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut swap_copies_2)).prefix_inc();
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<Swapped>,
    ) -> LvalueRef<Swapped> {
        let o = (o.as_ptr() as *mut Swapped);
        let this = (this.as_ptr() as *mut Swapped);
        let mut t: i32 = (*this).v;
        (*this).v = (*o).v;
        (*o).v = t;
        return LvalueRef::bind(&mut (*this));
    }
}
impl CopyAssignable for Swapped {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            Swapped::constructor_2(LvalueRef::bind((src.as_ptr() as *const Swapped)))
        );
        Swapped::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl MoveAssignable for Swapped {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            Swapped::constructor_2(LvalueRef::bind((src.as_ptr() as *mut Swapped)))
        );
        Swapped::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct HoldsSwapped {
    pub s: Swapped,
}
impl HoldsSwapped {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<HoldsSwapped>>) {
        let _a0 = (_a0.as_ptr() as *const HoldsSwapped);
        Swapped::constructor_2(&raw mut (*this).s, LvalueRef::bind(&(*_a0).s));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<HoldsSwapped>) {
        let _a0 = (_a0.as_ptr() as *mut HoldsSwapped);
        Swapped::constructor_2(&raw mut (*this).s, LvalueRef::bind(&(*_a0).s));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct VoidAssign {
    pub x: i32,
}
impl VoidAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<VoidAssign>>) {
        let this = (this.as_ptr() as *mut VoidAssign);
        let o = (o.as_ptr() as *const VoidAssign);
        (*this).x = (((*o).x) + (5));
    }
}
impl CopyAssignable for VoidAssign {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        VoidAssign::copy_assign(this, LvalueRef::bind((src.as_ptr() as *const VoidAssign)));
        this
    }
}
impl MoveAssignable for VoidAssign {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        VoidAssign::copy_assign(this, LvalueRef::bind((src.as_ptr() as *mut VoidAssign)));
        this
    }
}
impl Default for VoidAssign {
    fn default() -> Self {
        unsafe { VoidAssign { x: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable,
)]
#[memberwise(copy_assign)]
pub struct HoldsVoidAssign {
    pub v: VoidAssign,
}
impl HoldsVoidAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for HoldsVoidAssign {
    fn default() -> Self {
        unsafe {
            HoldsVoidAssign {
                v: <VoidAssign>::default(),
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Partial::constructor_1(1, 100));
    object!(b, Partial::constructor_1(2, 200));
    object!(c, Partial::constructor_1(3, 300));
    assign!(a = b);
    assert!((((a.v) == (2)) && ((a.keep) == (100))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (1)));
    assign!(c = (*((assign!(a = b)).as_ptr() as *mut Partial)));
    assert!((((c.v) == (2)) && ((c.keep) == (300))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (3)));
    ({
        let _o: *const Partial = &a;
        assign!(a = *_o)
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (3)));
    {
        temporary!(__tmp_4: Partial = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_4, Partial::constructor_1(&raw mut __tmp_4, 9, 900));
            assign!(a = __tmp_4)
        })
    };
    assert!((((a.v) == (9)) && ((a.keep) == (100))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (4)));
    let ra: *mut Partial = &mut a;
    assign!((*ra) = c);
    assert!(((a.v) == (2)));
    let mut pa: *mut Partial = (&mut a as *mut Partial);
    assign!((*pa) = b);
    assert!(((a.v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (6)));
    object!(h, (Holder), |h| {
        Partial::constructor_1(&raw mut (*h).p, 4, 40);
        {
            Partial::constructor_1(&raw mut (*&raw mut (*h).arr)[0], 5, 50);
            Partial::constructor_1(&raw mut (*&raw mut (*h).arr)[1], 6, 60);
        };
    });
    assign!(h.p = b);
    assign!(h.arr[(1) as usize] = c);
    assert!((((h.p.v) == (2)) && ((h.p.keep) == (40))));
    assert!((((h.arr[(1) as usize].v) == (2)) && ((h.arr[(1) as usize].keep) == (60))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (8)));
    let mut n: NonConstAssign = <NonConstAssign>::default();
    let mut n1: NonConstAssign = <NonConstAssign>::default();
    let mut n2: NonConstAssign = <NonConstAssign>::default();
    let cn: NonConstAssign = <NonConstAssign>::default();
    NonConstAssign::operator_assign_2(LvalueRef::bind(&raw mut n1), LvalueRef::bind(&mut n));
    NonConstAssign::operator_assign_3(LvalueRef::bind(&raw mut n2), LvalueRef::bind(&cn));
    assert!(((n1.mark) == (1)));
    assert!(((n2.mark) == (10)));
    let mut r: RefQualified = <RefQualified>::default();
    let mut r1: RefQualified = <RefQualified>::default();
    assign!(r1 = r);
    assert!(((r1.mark) == (1)));
    object!(h2, (Holder), |h2| {
        Partial::constructor_1(&raw mut (*h2).p, 7, 70);
        {
            Partial::constructor_1(&raw mut (*&raw mut (*h2).arr)[0], 8, 80);
            Partial::constructor_1(&raw mut (*&raw mut (*h2).arr)[1], 9, 90);
        };
    });
    assign!(h2 = h);
    assert!((((h2.p.v) == (2)) && ((h2.p.keep) == (70))));
    assert!((((h2.arr[(1) as usize].v) == (2)) && ((h2.arr[(1) as usize].keep) == (90))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (11)));
    object!(cc1, CopyCounted::constructor_1(1));
    object!(cc2, CopyCounted::constructor_1(2));
    assign!(cc1 = cc2);
    assert!(((cc1.v) == (2)));
    object!(hc1, (HasCopyCounted), |hc1| {
        CopyCounted::constructor_1(&raw mut (*hc1).c, 1);
        {
            CopyCounted::constructor_1(&raw mut (*&raw mut (*hc1).arr)[0], 2);
            CopyCounted::constructor_1(&raw mut (*&raw mut (*hc1).arr)[1], 3);
        };
    });
    object!(hc2, (HasCopyCounted), |hc2| {
        CopyCounted::constructor_1(&raw mut (*hc2).c, 4);
        {
            CopyCounted::constructor_1(&raw mut (*&raw mut (*hc2).arr)[0], 5);
            CopyCounted::constructor_1(&raw mut (*&raw mut (*hc2).arr)[1], 6);
        };
    });
    assign!(hc1 = hc2);
    assert!(
        ((((hc1.c.v) == (4)) && ((hc1.arr[(0) as usize].v) == (5)))
            && ((hc1.arr[(1) as usize].v) == (6)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (0)));
    object!(e1, ExplicitOperatorCall::constructor_1());
    object!(e2, ExplicitOperatorCall::constructor_1());
    CxxVector::push_back_rvalue((&mut e1.w).bind_lvalue(), (&mut (5)).bind_rvalue());
    assign!(e2 = e1);
    assert!(
        ((((CxxVector::size((&mut e2.w).bind_lvalue_const())) == (1_usize))
            && ((*CxxVector::element((&mut e2.w).bind_lvalue(), (0_usize))) == (5)))
            && ((CxxVector::size((&mut e1.w).bind_lvalue_const())) == (1_usize)))
    );
    object!(sw1, Swapped::constructor_1(1));
    object!(sw2, Swapped::constructor_1(2));
    {
        temporary!(__tmp_5: Swapped = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_5,
                Swapped::constructor_2(&raw mut __tmp_5, LvalueRef::bind(&sw2))
            );
            Swapped::copy_assign(
                LvalueRef::bind(&raw mut sw1),
                ParameterObject::bind(&mut __tmp_5),
            )
        })
    };
    assert!(
        (((sw1.v) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut swap_copies_2)) == (1)))
    );
    object!(hs1, (HoldsSwapped), |hs1| {
        Swapped::constructor_1(&raw mut (*hs1).s, 3);
    });
    object!(hs2, (HoldsSwapped), |hs2| {
        Swapped::constructor_1(&raw mut (*hs2).s, 4);
    });
    assign!(hs1 = hs2);
    assert!(
        (((hs1.s.v) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut swap_copies_2)) == (2)))
    );
    let mut hv1: HoldsVoidAssign = <HoldsVoidAssign>::default();
    let mut hv2: HoldsVoidAssign = <HoldsVoidAssign>::default();
    assign!(hv1 = hv2);
    assert!(((hv1.v.x) == (5)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const assigns_0);
    std::cell::LazyCell::force(&*&raw const copies_1);
    std::cell::LazyCell::force(&*&raw const swap_copies_2);
}
