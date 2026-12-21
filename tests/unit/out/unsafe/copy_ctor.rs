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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Counted {
    pub v: i32,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Counted>>) {
        let o = (o.as_ptr() as *const Counted);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct NonConst {
    pub mark: i32,
}
impl NonConst {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<NonConst>) {
        let o = (o.as_ptr() as *mut NonConst);
        (&raw mut (*this).mark).write((((*o).mark) + (1)));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<NonConst>>) {
        let o = (o.as_ptr() as *const NonConst);
        (&raw mut (*this).mark).write((((*o).mark) + (10)));
    }
}
impl Default for NonConst {
    fn default() -> Self {
        unsafe { NonConst { mark: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Ignored {
    pub v: i32,
}
impl Ignored {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Ignored>>) {
        let _a0 = (_a0.as_ptr() as *const Ignored);
        (&raw mut (*this).v).write(-1_i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Holder {
    pub c: Counted,
    pub arr: [Counted; 2],
}
impl Holder {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Holder>>) {
        let _a0 = (_a0.as_ptr() as *const Holder);
        Counted::constructor_2(&raw mut (*this).c, LvalueRef::bind(&(*_a0).c));
        for __tmp_0 in 0..2 {
            Counted::constructor_2(
                &raw mut (*&raw mut (*this).arr)[__tmp_0],
                LvalueRef::bind(&(*_a0).arr[(__tmp_0)]),
            );
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = (_a0.as_ptr() as *mut Holder);
        Counted::constructor_2(&raw mut (*this).c, LvalueRef::bind(&(*_a0).c));
        for __tmp_1 in 0..2 {
            Counted::constructor_2(
                &raw mut (*&raw mut (*this).arr)[__tmp_1],
                LvalueRef::bind(&(*_a0).arr[(__tmp_1)]),
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Box_int_ {
    pub val: i32,
}
impl Box_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).val).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Box_int_>>) {
        let o = (o.as_ptr() as *const Box_int_);
        (&raw mut (*this).val).write((*o).val);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Box_int_>) {
        let _a0 = (_a0.as_ptr() as *mut Box_int_);
        (&raw mut (*this).val).write((*_a0).val);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Owner {
    pub box_: Box_int_,
}
impl Owner {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Owner>>) {
        let _a0 = (_a0.as_ptr() as *const Owner);
        Box_int_::constructor_2(&raw mut (*this).box_, LvalueRef::bind(&(*_a0).box_));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Owner>) {
        let _a0 = (_a0.as_ptr() as *mut Owner);
        Box_int_::constructor_3(&raw mut (*this).box_, RvalueRef::bind(&mut (*_a0).box_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct OutOfLine {
    pub v: i32,
}
impl OutOfLine {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<OutOfLine>>) {
        let o = (o.as_ptr() as *const OutOfLine);
        (&raw mut (*this).v).write((((*o).v) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl OutOfLine {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct Tracked {
    pub copied_from: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Tracked>>) {
        let o = (o.as_ptr() as *const Tracked);
        (&raw mut (*this).copied_from).write(0);
        (*(&raw const (*o).copied_from).cast_mut()).prefix_inc();
    }
}
impl CopyAssignable for Tracked {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Tracked>>,
    ) -> LvalueRef<Tracked> {
        let this = (this.as_ptr() as *mut Tracked);
        let o = (o.as_ptr() as *const Tracked);
        (*(&raw const (*o).copied_from).cast_mut()).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for Tracked {
    fn default() -> Self {
        unsafe { Tracked { copied_from: 0 } }
    }
}
pub unsafe fn touch_1(mut t: *const Tracked) {
    (*(&raw const (*t).copied_from).cast_mut()).prefix_inc();
}
pub unsafe fn by_value_2(c: ParameterObject<Counted>) -> i32 {
    let c = (c.as_ptr() as *mut Counted);
    return (*c).v;
}
pub unsafe fn make_3(__return: *mut Counted, mut v: i32) {
    object!(c, Counted::constructor_1(v));
    Counted::constructor_2(__return, LvalueRef::bind(&c));
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct SelfPtr {
    pub self_: *mut SelfPtr,
}
impl SelfPtr {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).self_).write(this);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<SelfPtr>>) {
        let _a0 = (_a0.as_ptr() as *const SelfPtr);
        (&raw mut (*this).self_).write(this);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<SelfPtr>) {
        let _a0 = (_a0.as_ptr() as *mut SelfPtr);
        (&raw mut (*this).self_).write(this);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct EmptyBase {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Derived {
    pub c: Counted,
}
impl Derived {
    pub unsafe fn constructor_1(this: *mut Self) {
        Counted::constructor_1(&raw mut (*this).c, 20);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = (_a0.as_ptr() as *const Derived);
        Counted::constructor_2(&raw mut (*this).c, LvalueRef::bind(&(*_a0).c));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Derived>) {
        let _a0 = (_a0.as_ptr() as *mut Derived);
        Counted::constructor_2(&raw mut (*this).c, LvalueRef::bind(&(*_a0).c));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Counted::constructor_1(1));
    object!(b, Counted::constructor_2(LvalueRef::bind(&a)));
    object!(c, Counted::constructor_2(LvalueRef::bind(&a)));
    object!(d, Counted::constructor_2(LvalueRef::bind(&a)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (3)));
    assert!(((((b.v) == (1)) && ((c.v) == (1))) && ((d.v) == (1))));
    {
        temporary!(__tmp_2: Counted = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_2,
                    Counted::constructor_2(&raw mut __tmp_2, LvalueRef::bind(&a))
                );
                by_value_2(ParameterObject::bind(&mut __tmp_2))
            }) == (1))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (4)));
    object!(e, (Counted), |e| make_3(e, 5,));
    assert!(((e.v) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    object!(f, Counted::constructor_1(6));
    assert!(((f.v) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    object!(g, Counted::constructor_1(7));
    object!(h, Counted::constructor_2(LvalueRef::bind(&g)));
    assert!(((h.v) == (7)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (6)));
    object!(hold, (Holder), |hold| {
        Counted::constructor_1(&raw mut (*hold).c, 8);
        {
            Counted::constructor_1(&raw mut (*&raw mut (*hold).arr)[0], 9);
            Counted::constructor_1(&raw mut (*&raw mut (*hold).arr)[1], 10);
        };
    });
    object!(hold2, Holder::constructor_2(LvalueRef::bind(&hold)));
    assert!(
        ((((hold2.c.v) == (8)) && ((hold2.arr[(0) as usize].v) == (9)))
            && ((hold2.arr[(1) as usize].v) == (10)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (9)));
    object!(vec_, (CxxVector<Counted>), |vec_| Constructor::construct(
        (vec_),
        ()
    ));
    CxxVector::push_back((&mut vec_).bind_lvalue(), (&mut a).bind_lvalue_const());
    assert!(
        (((*((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Counted))
            .v)
            == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (10)));
    object!(i1, Ignored::constructor_1(1));
    object!(i2, Ignored::constructor_2(LvalueRef::bind(&i1)));
    assert!((((i1.v) == (1)) && ((i2.v) == (-1_i32))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (11)));
    object!(o, (Owner), |o| {
        Box_int_::constructor_1(&raw mut (*o).box_, 3);
    });
    object!(o2, Owner::constructor_3(RvalueRef::bind(&mut o)));
    assert!(((o2.box_.val) == (3)));
    object!(ol1, OutOfLine::constructor_1(5));
    object!(ol2, OutOfLine::constructor_2(LvalueRef::bind(&ol1)));
    assert!(((ol2.v) == (105)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (12)));
    let mut n: NonConst = <NonConst>::default();
    object!(n1, NonConst::constructor_2(LvalueRef::bind(&mut n)));
    let cn: NonConst = <NonConst>::default();
    object!(n2, NonConst::constructor_3(LvalueRef::bind(&cn)));
    assert!(((n1.mark) == (1)));
    assert!(((n2.mark) == (10)));
    let mut t1: Tracked = <Tracked>::default();
    object!(t2, Tracked::constructor_2(LvalueRef::bind(&t1)));
    assign!(t2 = t1);
    assert!(((t1.copied_from) == (2)));
    let ct: Tracked = <Tracked>::default();
    object!(t3, Tracked::constructor_2(LvalueRef::bind(&ct)));
    touch_1((&ct as *const Tracked));
    assert!(((ct.copied_from) == (2)));
    let mut before: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    object!(der, Derived::constructor_1());
    object!(der2, Derived::constructor_3(LvalueRef::bind(&der)));
    assert!(
        (((der2.c.v) == (20))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (1))))
    );
    object!(range, (CxxVector<Counted>), |range| {
        temporary!(__tmp_3: RandomAccessIterator<Counted> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<Counted> = ZeroInitialization::zero_init());
        {
            Constructor::construct((range), ());
            let mut __pos = CxxVector::<Counted, CxxAllocator<Counted>>::end((range).bind_lvalue());
            CxxVector::<Counted, CxxAllocator<Counted>>::insert_iterators(
                (range).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(
                    __tmp_3,
                    (&raw mut __tmp_3).write(CxxVector::begin((&mut vec_).bind_lvalue()))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_4,
                    (&raw mut __tmp_4).write(CxxVector::end((&mut vec_).bind_lvalue()))
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!(
        ((((*((CxxVector::element((&mut range).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Counted))
            .v)
            == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (2))))
    );
    object!(selfs, (CxxVector<SelfPtr>), |selfs| Constructor::construct(
        (selfs),
        ()
    ));
    CxxVector::reserve((&mut selfs).bind_lvalue(), (2_usize));
    {
        temporary!(__tmp_5: SelfPtr = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut selfs).bind_lvalue(),
            (temporary!(__tmp_5, SelfPtr::constructor_1(&raw mut __tmp_5))).bind_rvalue(),
        )
    };
    object!(self_src, SelfPtr::constructor_1());
    CxxVector::push_back(
        (&mut selfs).bind_lvalue(),
        (&mut self_src).bind_lvalue_const(),
    );
    assert!(
        ((((*((CxxVector::element((&mut selfs).bind_lvalue(), (0_usize))).as_ptr()
            as *mut SelfPtr))
            .self_)
            == (&mut (*((CxxVector::element((&mut selfs).bind_lvalue(), (0_usize))).as_ptr()
                as *mut SelfPtr)) as *mut SelfPtr))
            && (((*((CxxVector::element((&mut selfs).bind_lvalue(), (1_usize))).as_ptr()
                as *mut SelfPtr))
                .self_)
                == (&mut (*((CxxVector::element((&mut selfs).bind_lvalue(), (1_usize))).as_ptr()
                    as *mut SelfPtr)) as *mut SelfPtr)))
    );
    object!(temps, (CxxVector<Counted>), |temps| Constructor::construct(
        (temps),
        ()
    ));
    CxxVector::reserve((&mut temps).bind_lvalue(), (1_usize));
    {
        temporary!(__tmp_6: Counted = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut temps).bind_lvalue(),
            (temporary!(__tmp_6, Counted::constructor_1(&raw mut __tmp_6, 30))).bind_rvalue(),
        )
    };
    assert!(
        ((((*((CxxVector::element((&mut temps).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Counted))
            .v)
            == (30))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (3))))
    );
    return 0;
}
impl Constructor<(LvalueRef<Self>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Counted::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        Counted::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Counted::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for SelfPtr {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        SelfPtr::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for SelfPtr {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        SelfPtr::constructor_2(__return, LvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
}
