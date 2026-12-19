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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Alloc_Counted_ {
    pub id: i32,
}
impl Alloc_Counted_ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut Counted {
        let this = (this.as_ptr() as *mut Alloc_Counted_);
        let mut a: CxxAllocator<Counted> = CxxAllocator::zero_init();
        let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        return <CxxAllocator<Counted> as Cpp17Allocator>::allocate((&mut a).bind_lvalue(), (n));
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut Counted, mut n: usize) {
        let this = (this.as_ptr() as *mut Alloc_Counted_);
        let mut a: CxxAllocator<Counted> = CxxAllocator::zero_init();
        let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        <CxxAllocator<Counted> as Cpp17Allocator>::deallocate((&mut a).bind_lvalue(), (p), (n));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Alloc_Counted_ {
    fn default() -> Self {
        unsafe { Alloc_Counted_ { id: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Alloc_int_ {
    pub id: i32,
}
impl Alloc_int_ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr() as *mut Alloc_int_);
        let mut a: CxxAllocator<i32> = CxxAllocator::zero_init();
        let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        return <CxxAllocator<i32> as Cpp17Allocator>::allocate((&mut a).bind_lvalue(), (n));
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut i32, mut n: usize) {
        let this = (this.as_ptr() as *mut Alloc_int_);
        let mut a: CxxAllocator<i32> = CxxAllocator::zero_init();
        let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        <CxxAllocator<i32> as Cpp17Allocator>::deallocate((&mut a).bind_lvalue(), (p), (n));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Alloc_int_ {
    fn default() -> Self {
        unsafe { Alloc_int_ { id: 0 } }
    }
}
pub static mut defaults_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copies_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut destroyed_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<Counted >>)]
#[constructor(constructor_3, RvalueRef<Counted >)]
pub struct Counted {
    pub v: i32,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(7);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut defaults_0)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<Counted>>) {
        let other = (other.as_ptr() as *const Counted);
        (&raw mut (*this).v).write((*other).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<Counted>) {
        let other = (other.as_ptr() as *mut Counted);
        (&raw mut (*this).v).write((*other).v);
        (*other).v = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)).prefix_inc();
    }
}
impl Destructible for Counted {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Counted);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_3)).prefix_inc();
    }
}
pub unsafe fn reset_4() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut defaults_0)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_3)) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_3))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1))
    };
}
pub unsafe fn test_5() {
    reset_4();
    object!(v, (CxxVector<Counted, Alloc_Counted_>), |v| {
        Constructor::constructor((v), ((2_usize),))
    });
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut defaults_0)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (0)))
    );
    assert!(
        ((((*CxxVector::element((&mut v).bind_lvalue(), (0_usize))).v) == (7))
            && (((*CxxVector::element((&mut v).bind_lvalue(), (1_usize))).v) == (7)))
    );
    CxxVector::reserve((&mut v).bind_lvalue(), (8_usize));
    reset_4();
    CxxVector::resize((&mut v).bind_lvalue(), (3_usize));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut defaults_0)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (0)))
    );
    object!(c, Counted::constructor_1());
    c.v = 5;
    reset_4();
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut c).bind_lvalue_const());
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut defaults_0)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (0)))
    );
    assert!(
        ((((*CxxVector::element((&mut v).bind_lvalue(), (3_usize))).v) == (5)) && ((c.v) == (5)))
    );
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut c).bind_rvalue());
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut defaults_0)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (1)))
    );
    assert!(
        ((((*CxxVector::element((&mut v).bind_lvalue(), (4_usize))).v) == (5)) && ((c.v) == (0)))
    );
}
pub unsafe fn test_6() {
    {
        object!(v, (CxxVector<Counted, Alloc_Counted_>), |v| {
            Constructor::constructor((v), ((3_usize),))
        });
        reset_4();
        CxxVector::pop_back((&mut v).bind_lvalue());
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_3)) == (1)));
        CxxVector::resize((&mut v).bind_lvalue(), (1_usize));
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_3)) == (2)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_3)) == (3)));
}
pub unsafe fn test_7() {
    let mut a: Alloc_int_ = <Alloc_int_>::default();
    assert!(
        ((<Alloc_int_ as AllocatorTraits>::max_size((&mut a).bind_lvalue_const()))
            == (((-1_i32 as usize) as u64).wrapping_div((::std::mem::size_of::<i32>() as u64))
                as <Alloc_int_ as AllocatorTraits>::SizeType))
    );
}
pub unsafe fn test_8() {
    let mut a: Alloc_int_ = <Alloc_int_>::default();
    a.id = 3;
    object!(b, (Alloc_int_), |b| {
        <Alloc_int_ as AllocatorTraits>::select_on_container_copy_construction(
            (b),
            (&mut a).bind_lvalue_const(),
        )
    });
    assert!(((b.id) == (3)));
    object!(v, (CxxVector<i32, Alloc_int_>), |v| {
        Constructor::constructor((v), ((&mut a).bind_lvalue_const(),))
    });
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        CopyConstructible::copy_constructor((u), (&mut v).bind_lvalue_const())
    });
    {
        temporary!(__tmp_0: Alloc_int_ = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_0,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_0),
                    CxxVector::get_allocator((&mut u).bind_lvalue_const())
                )
            ))
            .id) == (3))
        )
    };
    assert!(
        (((CxxVector::size((&mut u).bind_lvalue_const())) == (1_usize))
            && ((*CxxVector::element((&mut u).bind_lvalue(), (0_usize))) == (1)))
    );
}
pub static mut allocator_constructed_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut allocator_destroyed_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct FullAlloc_int_ {
    pub id: i32,
}
impl FullAlloc_int_ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr() as *mut FullAlloc_int_);
        return Box::leak((0..n).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut i32, mut n: usize) {
        let this = (this.as_ptr() as *mut FullAlloc_int_);
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
    }
    pub unsafe fn construct(this: LvalueRef<Self>, mut p: *mut i32, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr() as *mut FullAlloc_int_);
        let value = (value.as_ptr() as *const i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_constructed_9)).prefix_inc();
        (*p) = (*value);
    }
    pub unsafe fn destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr() as *mut FullAlloc_int_);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_destroyed_10)).prefix_inc();
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const FullAlloc_int_);
        return 100_usize;
    }
    pub unsafe fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
    ) -> FullAlloc_int_ {
        let this = (this.as_ptr() as *const FullAlloc_int_);
        let mut a: FullAlloc_int_ = <FullAlloc_int_>::default();
        a.id = (((*this).id) + (1));
        return a;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for FullAlloc_int_ {
    fn default() -> Self {
        unsafe { FullAlloc_int_ { id: 0 } }
    }
}
pub unsafe fn test_11() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    CxxVector::reserve((&mut v).bind_lvalue(), (2_usize));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_constructed_9)) = 0;
    let mut x: i32 = 5;
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut x).bind_lvalue_const());
    assert!(((*CxxVector::element((&mut v).bind_lvalue(), (0_usize))) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_constructed_9)) == (1)));
}
pub unsafe fn test_12() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    let mut x: i32 = 5;
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut x).bind_lvalue_const());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_destroyed_10)) = 0;
    CxxVector::pop_back((&mut v).bind_lvalue());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_destroyed_10)) == (1)));
}
pub unsafe fn test_13() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    assert!(((CxxVector::max_size((&mut v).bind_lvalue_const())) == (100_usize)));
}
pub unsafe fn test_14() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    object!(u, (CxxVector<i32, FullAlloc_int_>), |u| {
        CopyConstructible::copy_constructor((u), (&mut v).bind_lvalue_const())
    });
    {
        temporary!(__tmp_1: FullAlloc_int_ = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_1,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_1),
                    CxxVector::get_allocator((&mut u).bind_lvalue_const())
                )
            ))
            .id) == (1))
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_5();
    test_6();
    test_7();
    test_8();
    test_11();
    test_12();
    test_13();
    test_14();
    return 0;
}
impl Cpp17Allocator for Alloc_Counted_ {
    type ValueType = Counted;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut Counted {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut Counted, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl HasDestroy<Counted> for Alloc_Counted_ {
    type Type = FalseType;
}
impl Cpp17Allocator for Alloc_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut i32 {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut i32, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl HasDestroy<i32> for Alloc_int_ {
    type Type = FalseType;
}
impl HasDestroy<i32> for FullAlloc_int_ {
    type Type = TrueType;
}
impl Cpp17Allocator for FullAlloc_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut i32 {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut i32, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
    unsafe fn max_size(a: LvalueRef<Const<Self>>) -> usize {
        let a = (a.as_ptr() as *const Self);
        Self::max_size(LvalueRef::bind(&raw const (*a)))
    }
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        __return.write(Self::select_on_container_copy_construction(
            LvalueRef::bind(&raw const (*a)),
        ));
    }
}
impl HasConstruct<Counted, ()> for Alloc_Counted_ {
    type Type = FalseType;
}
impl HasConstruct<Counted, (RvalueRef<Counted>,)> for Alloc_Counted_ {
    type Type = FalseType;
}
impl HasConstruct<Counted, (LvalueRef<Const<Counted>>,)> for Alloc_Counted_ {
    type Type = FalseType;
}
impl HasConstruct<i32, (RvalueRef<i32>,)> for Alloc_int_ {
    type Type = FalseType;
}
impl HasConstruct<i32, (LvalueRef<Const<i32>>,)> for Alloc_int_ {
    type Type = FalseType;
}
impl Cpp17AllocatorDestroy<i32> for FullAlloc_int_ {
    unsafe fn destroy(a: LvalueRef<Self>, p: *mut i32) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::destroy(LvalueRef::bind(&raw mut (*a)), p));
    }
}
impl HasConstruct<i32, (RvalueRef<i32>,)> for FullAlloc_int_ {
    type Type = TrueType;
}
impl HasConstruct<i32, (LvalueRef<Const<i32>>,)> for FullAlloc_int_ {
    type Type = TrueType;
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for FullAlloc_int_ {
    unsafe fn construct(a: LvalueRef<Self>, p: *mut i32, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        &(Self::construct(LvalueRef::bind(&raw mut (*a)), p, LvalueRef::bind(args)));
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for FullAlloc_int_ {
    unsafe fn construct(a: LvalueRef<Self>, p: *mut i32, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *const i32);
        &(Self::construct(LvalueRef::bind(&raw mut (*a)), p, LvalueRef::bind(args)));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const defaults_0);
    std::cell::LazyCell::force(&*&raw const copies_1);
    std::cell::LazyCell::force(&*&raw const moves_2);
    std::cell::LazyCell::force(&*&raw const destroyed_3);
    std::cell::LazyCell::force(&*&raw const allocator_constructed_9);
    std::cell::LazyCell::force(&*&raw const allocator_destroyed_10);
}
