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
#[derive(
    CppRecord, DefaultInitializable, Memberwise, MoveConstructible, MoveAssignable, Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Counted >>)]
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
#[derive(CppRecord, Destructible, Memberwise, MoveConstructible, MoveAssignable, Swappable)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<NonConst >)]
#[constructor(constructor_3, LvalueRef<Const<NonConst >>)]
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
#[derive(
    CppRecord, DefaultInitializable, Memberwise, MoveConstructible, MoveAssignable, Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Ignored >>)]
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
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
pub struct Holder {
    pub c: Counted,
    pub arr: [Counted; 2],
}
impl Holder {}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Memberwise)]
#[memberwise(move_constructor)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Box_int_ >>)]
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
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Memberwise)]
#[memberwise(copy_constructor, move_constructor)]
#[derive(Conversions)]
#[conversions(copy, move)]
pub struct Owner {
    pub box_: Box_int_,
}
impl Owner {}
#[repr(C)]
#[derive(
    CppRecord, DefaultInitializable, Memberwise, MoveConstructible, MoveAssignable, Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<OutOfLine >>)]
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
#[derive(CppRecord, Destructible, MoveConstructible, MoveAssignable, Swappable, Conversions)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<Tracked >>)]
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
    unsafe fn copy_assign(this: *mut Self, o: LvalueRef<Const<Tracked>>) -> *mut Tracked {
        let o = (o.as_ptr() as *const Tracked);
        (*(&raw const (*o).copied_from).cast_mut()).prefix_inc();
        return &mut (*this);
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
#[derive(CppRecord, Destructible, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<SelfPtr >>)]
#[constructor(constructor_3, RvalueRef<SelfPtr >)]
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct EmptyBase {}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Derived {
    pub c: Counted,
}
impl Derived {
    pub unsafe fn constructor_1(this: *mut Self) {
        Counted::constructor_1(&raw mut (*this).c, 20);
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
    assert!((((b.v) == (1)) && ((c.v) == (1))) && ((d.v) == (1)));
    assert!(
        (({
            let mut _c: Counted = ZeroInitialization::zero_init();
            Counted::constructor_2(&raw mut _c, LvalueRef::bind(&a));
            by_value_2(ParameterObject::bind(&mut _c))
        }) == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (4)));
    object!(e, Counted, |e| make_3(e, 5,));
    assert!(((e.v) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    object!(f, Counted::constructor_1(6));
    assert!(((f.v) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    object!(g, Counted::constructor_1(7));
    object!(h, Counted::constructor_2(LvalueRef::bind(&g)));
    assert!(((h.v) == (7)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (6)));
    object!(hold, Holder, |hold| {
        Counted::constructor_1(&raw mut (*hold).c, 8);
        {
            Counted::constructor_1(&raw mut (*&raw mut (*hold).arr)[0], 9);
            Counted::constructor_1(&raw mut (*&raw mut (*hold).arr)[1], 10);
        };
    });
    object!(hold2, Holder, |hold2| {
        <Holder as CopyConstructible>::copy_constructor(hold2, LvalueRef::bind(&hold))
    });
    assert!(
        (((hold2.c.v) == (8)) && ((hold2.arr[(0) as usize].v) == (9)))
            && ((hold2.arr[(1) as usize].v) == (10))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (9)));
    let mut vec_: UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>> = {
        let mut __v: UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut vec_).bind::<LvalueRef<UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>>>(),
        (&mut a).bind::<LvalueRef<Const<Counted>>>(),
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut vec_)
                .bind::<LvalueRef<UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>>>(),
            0_usize
        ))
        .v) == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (10)));
    object!(i1, Ignored::constructor_1(1));
    object!(i2, Ignored::constructor_2(LvalueRef::bind(&i1)));
    assert!(((i1.v) == (1)) && ((i2.v) == (-1_i32)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (11)));
    object!(o, Owner, |o| {
        Box_int_::constructor_1(&raw mut (*o).box_, 3);
    });
    object!(o2, Owner, |o2| {
        <Owner as MoveConstructible>::move_constructor(o2, RvalueRef::bind(&mut o))
    });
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
    object!(der2, Derived, |der2| {
        <Derived as CopyConstructible>::copy_constructor(der2, LvalueRef::bind(&der))
    });
    assert!(
        ((der2.c.v) == (20))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (1)))
    );
    let mut range: UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>> = {
        let mut __v: UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, ());
        UnsafeCxxVector::<Counted, UnsafeCxxStdAllocator<Counted>>::insert_iterators(
            LvalueRef::bind(&raw mut __v),
            UnsafeCxxVector::<Counted, UnsafeCxxStdAllocator<Counted>>::end(LvalueRef::bind(
                &raw mut __v,
            )),
            UnsafeCxxVector::begin(
                (&mut vec_)
                    .bind::<LvalueRef<UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>>>(),
            ),
            UnsafeCxxVector::end(
                (&mut vec_)
                    .bind::<LvalueRef<UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>>>(),
            ),
        );
        __v
    };
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut range)
                .bind::<LvalueRef<UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>>>(),
            0_usize
        ))
        .v) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (2)))
    );
    let mut selfs: UnsafeCxxVector<SelfPtr, UnsafeCxxStdAllocator<SelfPtr>> = {
        let mut __v: UnsafeCxxVector<SelfPtr, UnsafeCxxStdAllocator<SelfPtr>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::reserve(
        (&mut selfs).bind::<LvalueRef<UnsafeCxxVector<SelfPtr, UnsafeCxxStdAllocator<SelfPtr>>>>(),
        2_usize,
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut selfs).bind::<LvalueRef<UnsafeCxxVector<SelfPtr, UnsafeCxxStdAllocator<SelfPtr>>>>(),
        (temporary!(SelfPtr::constructor_1())).bind::<RvalueRef<SelfPtr>>(),
    );
    object!(self_src, SelfPtr::constructor_1());
    UnsafeCxxVector::push_back(
        (&mut selfs).bind::<LvalueRef<UnsafeCxxVector<SelfPtr, UnsafeCxxStdAllocator<SelfPtr>>>>(),
        (&mut self_src).bind::<LvalueRef<Const<SelfPtr>>>(),
    );
    assert!(( ( ( (*UnsafeCxxVector::element((& mut selfs ).bind::<LvalueRef<UnsafeCxxVector<SelfPtr , UnsafeCxxStdAllocator<SelfPtr > >>>(), 0_usize )) . self_ ) == ( ( & mut (*UnsafeCxxVector::element((& mut selfs ).bind::<LvalueRef<UnsafeCxxVector<SelfPtr , UnsafeCxxStdAllocator<SelfPtr > >>>(), 0_usize )) as *mut SelfPtr ) ) ) ) && ( ( ( (*UnsafeCxxVector::element((& mut selfs ).bind::<LvalueRef<UnsafeCxxVector<SelfPtr , UnsafeCxxStdAllocator<SelfPtr > >>>(), 1_usize )) . self_ ) == ( ( & mut (*UnsafeCxxVector::element((& mut selfs ).bind::<LvalueRef<UnsafeCxxVector<SelfPtr , UnsafeCxxStdAllocator<SelfPtr > >>>(), 1_usize )) as *mut SelfPtr ) ) ) ) );
    let mut temps: UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>> = {
        let mut __v: UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::reserve(
        (&mut temps).bind::<LvalueRef<UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>>>(),
        1_usize,
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut temps).bind::<LvalueRef<UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>>>(),
        (temporary!(Counted::constructor_1(30))).bind::<RvalueRef<Counted>>(),
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut temps)
                .bind::<LvalueRef<UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>>>(),
            0_usize
        ))
        .v) == (30))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (3)))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
}
