#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut allocations_0: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut deallocations_1: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut next_id_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Alloc_int_ {
    pub id: i32,
}
impl Alloc_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut id: i32) {
        (&raw mut (*this).id).write(id);
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr() as *mut Alloc_int_);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[((*this).id) as usize]
            .prefix_inc();
        return Box::leak((0..n).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut i32, mut n: usize) {
        let this = (this.as_ptr() as *mut Alloc_int_);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_1))[((*this).id) as usize]
            .prefix_inc();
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
}
impl Default for Alloc_int_ {
    fn default() -> Self {
        unsafe {
            Alloc_int_ {
                id: (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)),
            }
        }
    }
}
pub unsafe fn operator_eq_3(
    a: LvalueRef<Const<Alloc_int_>>,
    b: LvalueRef<Const<Alloc_int_>>,
) -> bool {
    let a = (a.as_ptr() as *const Alloc_int_);
    let b = (b.as_ptr() as *const Alloc_int_);
    return (((*a).id) == ((*b).id));
}
pub unsafe fn test_4() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 5;
    object!(t, (CxxVector<i32, Alloc_int_>), |t| Constructor::construct(
        (t),
        ()
    ));
    CxxVector::push_back_rvalue((&mut t).bind_lvalue(), (&mut (1)).bind_rvalue());
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        temporary!(__tmp_0: Alloc_int_ = ZeroInitialization::zero_init());
        Constructor::construct(
            (u),
            (
                (&mut t).bind_lvalue_const(),
                (temporary!(__tmp_0, Alloc_int_::constructor_2(&raw mut __tmp_0, 6)))
                    .bind_lvalue_const(),
            ),
        )
    });
    assert!(
        (((CxxVector::size((&mut u).bind_lvalue_const())) == (1_usize))
            && ((CxxVector::element((&mut u).bind_lvalue(), (0_usize)).read()) == (1)))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(5) as usize]) == (1))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(6) as usize]) == (1))
    );
}
pub unsafe fn test_5() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 7;
    object!(rv, (CxxVector<i32, Alloc_int_>), |rv| {
        Constructor::construct((rv), ())
    });
    CxxVector::push_back_rvalue((&mut rv).bind_lvalue(), (&mut (1)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut rv).bind_lvalue());
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        temporary!(__tmp_1: Alloc_int_ = ZeroInitialization::zero_init());
        Constructor::construct(
            (u),
            (
                (&mut rv).bind_rvalue(),
                (temporary!(__tmp_1, Alloc_int_::constructor_2(&raw mut __tmp_1, 7)))
                    .bind_lvalue_const(),
            ),
        )
    });
    assert!(((CxxVector::data((&mut u).bind_lvalue())) == (p)));
    assert!(((CxxVector::element((&mut u).bind_lvalue(), (0_usize)).read()) == (1)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(7) as usize]) == (1))
    );
}
pub unsafe fn test_6() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 8;
    object!(rv, (CxxVector<i32, Alloc_int_>), |rv| {
        Constructor::construct((rv), ())
    });
    CxxVector::push_back_rvalue((&mut rv).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut rv).bind_lvalue(), (&mut (2)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut rv).bind_lvalue());
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        temporary!(__tmp_2: Alloc_int_ = ZeroInitialization::zero_init());
        Constructor::construct(
            (u),
            (
                (&mut rv).bind_rvalue(),
                (temporary!(__tmp_2, Alloc_int_::constructor_2(&raw mut __tmp_2, 9)))
                    .bind_lvalue_const(),
            ),
        )
    });
    assert!(((CxxVector::data((&mut u).bind_lvalue())) != (p)));
    assert!(
        ((((CxxVector::size((&mut u).bind_lvalue_const())) == (2_usize))
            && ((CxxVector::element((&mut u).bind_lvalue(), (0_usize)).read()) == (1)))
            && ((CxxVector::element((&mut u).bind_lvalue(), (1_usize)).read()) == (2)))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(8) as usize]) == (2))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(9) as usize]) == (1))
    );
}
pub unsafe fn test_7() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 1;
    object!(a, (CxxVector<i32, Alloc_int_>), |a| Constructor::construct(
        (a),
        ()
    ));
    CxxVector::push_back_rvalue((&mut a).bind_lvalue(), (&mut (1)).bind_rvalue());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 2;
    object!(b, (CxxVector<i32, Alloc_int_>), |b| Constructor::construct(
        (b),
        ()
    ));
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (3)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut b).bind_lvalue());
    MoveAssignable::move_assign((&mut a).bind_lvalue(), (&mut b).bind_rvalue());
    assert!(((CxxVector::data((&mut a).bind_lvalue())) != (p)));
    assert!(((CxxVector::size((&mut a).bind_lvalue_const())) == (2_usize)));
    assert!(
        (((CxxVector::element((&mut a).bind_lvalue(), (0_usize)).read()) == (2))
            && ((CxxVector::element((&mut a).bind_lvalue(), (1_usize)).read()) == (3)))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(1) as usize]) == (2))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_1))[(1) as usize]) == (1))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(2) as usize]) == (2))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_1))[(2) as usize]) == (1))
    );
}
pub unsafe fn test_8() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 3;
    object!(a, (CxxVector<i32, Alloc_int_>), |a| Constructor::construct(
        (a),
        ()
    ));
    CxxVector::push_back_rvalue((&mut a).bind_lvalue(), (&mut (1)).bind_rvalue());
    object!(b, (CxxVector<i32, Alloc_int_>), |b| Constructor::construct(
        (b),
        ()
    ));
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (2)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut b).bind_lvalue());
    MoveAssignable::move_assign((&mut a).bind_lvalue(), (&mut b).bind_rvalue());
    assert!(((CxxVector::data((&mut a).bind_lvalue())) == (p)));
    assert!(((CxxVector::element((&mut a).bind_lvalue(), (0_usize)).read()) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(3) as usize]) == (2))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_1))[(3) as usize]) == (1))
    );
}
pub static mut always_equal_allocations_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    pub id: i32,
}
impl p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr() as *mut p90_move_assignment_always_equal_AlwaysEqualAlloc_int_);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut always_equal_allocations_9)).prefix_inc();
        return Box::leak((0..n).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut i32, mut n: usize) {
        let this = (this.as_ptr() as *mut p90_move_assignment_always_equal_AlwaysEqualAlloc_int_);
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
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    fn default() -> Self {
        unsafe { p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ { id: 0 } }
    }
}
pub unsafe fn operator_eq_10(
    _a0: LvalueRef<Const<p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>>,
    _a1: LvalueRef<Const<p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>>,
) -> bool {
    let _a0 = (_a0.as_ptr() as *const p90_move_assignment_always_equal_AlwaysEqualAlloc_int_);
    let _a1 = (_a1.as_ptr() as *const p90_move_assignment_always_equal_AlwaysEqualAlloc_int_);
    return true;
}
pub unsafe fn test_11() {
    object!(
        a,
        (CxxVector<i32, p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>),
        |a| Constructor::construct((a), ())
    );
    CxxVector::push_back_rvalue((&mut a).bind_lvalue(), (&mut (1)).bind_rvalue());
    object!(
        b,
        (CxxVector<i32, p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>),
        |b| Constructor::construct((b), ())
    );
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (2)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut b).bind_lvalue());
    MoveAssignable::move_assign((&mut a).bind_lvalue(), (&mut b).bind_rvalue());
    assert!(((CxxVector::data((&mut a).bind_lvalue())) == (p)));
    assert!(((CxxVector::element((&mut a).bind_lvalue(), (0_usize)).read()) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut always_equal_allocations_9)) == (2)));
}
pub static mut empty_allocations_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p91_move_assignment_empty_allocator_EmptyAlloc_int_ {
    __empty: u8,
}
impl p91_move_assignment_empty_allocator_EmptyAlloc_int_ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr() as *mut p91_move_assignment_empty_allocator_EmptyAlloc_int_);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut empty_allocations_12)).prefix_inc();
        return Box::leak((0..n).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut i32, mut n: usize) {
        let this = (this.as_ptr() as *mut p91_move_assignment_empty_allocator_EmptyAlloc_int_);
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
}
pub unsafe fn operator_eq_13(
    _a0: LvalueRef<Const<p91_move_assignment_empty_allocator_EmptyAlloc_int_>>,
    _a1: LvalueRef<Const<p91_move_assignment_empty_allocator_EmptyAlloc_int_>>,
) -> bool {
    let _a0 = (_a0.as_ptr() as *const p91_move_assignment_empty_allocator_EmptyAlloc_int_);
    let _a1 = (_a1.as_ptr() as *const p91_move_assignment_empty_allocator_EmptyAlloc_int_);
    return true;
}
pub unsafe fn test_14() {
    object!(
        a,
        (CxxVector<i32, p91_move_assignment_empty_allocator_EmptyAlloc_int_>),
        |a| Constructor::construct((a), ())
    );
    CxxVector::push_back_rvalue((&mut a).bind_lvalue(), (&mut (1)).bind_rvalue());
    object!(
        b,
        (CxxVector<i32, p91_move_assignment_empty_allocator_EmptyAlloc_int_>),
        |b| Constructor::construct((b), ())
    );
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (2)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut b).bind_lvalue());
    MoveAssignable::move_assign((&mut a).bind_lvalue(), (&mut b).bind_rvalue());
    assert!(((CxxVector::data((&mut a).bind_lvalue())) == (p)));
    assert!(((CxxVector::element((&mut a).bind_lvalue(), (0_usize)).read()) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut empty_allocations_12)) == (2)));
}
pub unsafe fn test_15() {
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        temporary!(__tmp_3: Alloc_int_ = ZeroInitialization::zero_init());
        Constructor::construct(
            (u),
            (
                (temporary!(__tmp_3, Alloc_int_::constructor_2(&raw mut __tmp_3, 7)))
                    .bind_lvalue_const(),
            ),
        )
    });
    {
        temporary!(__tmp_4: Alloc_int_ = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_4,
                Constructor::construct(
                    (&raw mut __tmp_4),
                    (CxxVector::get_allocator((&mut u).bind_lvalue_const()),)
                )
            ))
            .id) == (7))
        )
    };
    {
        temporary!(__tmp_5: Alloc_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_6: Alloc_int_ = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(
                    __tmp_5,
                    Constructor::construct(
                        (&raw mut __tmp_5),
                        (CxxVector::get_allocator((&mut u).bind_lvalue_const()),)
                    )
                );
                temporary!(__tmp_6, Alloc_int_::constructor_2(&raw mut __tmp_6, 7));
                operator_eq_3(LvalueRef::bind(&mut __tmp_5), LvalueRef::bind(&mut __tmp_6))
            })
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
    test_4();
    test_5();
    test_6();
    test_7();
    test_8();
    test_11();
    test_14();
    test_15();
    return 0;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Alloc_int_ {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _arg0: *const Self = a;
                operator_eq_10(LvalueRef::bind(_arg0), LvalueRef::bind(b))
            }),
        );
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p91_move_assignment_empty_allocator_EmptyAlloc_int_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _arg0: *const Self = a;
                operator_eq_13(LvalueRef::bind(_arg0), LvalueRef::bind(b))
            }),
        );
    }
}
impl Cpp17AllocatorDestroy<i32> for Alloc_int_ {}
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
impl Constructor<()> for Alloc_int_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for Alloc_int_ {
    unsafe fn construct_at(__return: *mut i32, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        __return.write((*args));
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for Alloc_int_ {
    unsafe fn construct_at(
        __return: *mut i32,
        a: LvalueRef<Self>,
        __args: (LvalueRef<Const<i32>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *const i32);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Alloc_int_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Cpp17AllocatorDestroy<i32> for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {}
impl Cpp17Allocator for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut i32 {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut i32, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Constructor<()> for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)>
    for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_
{
    unsafe fn construct_at(__return: *mut i32, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        __return.write((*args));
    }
}
impl Cpp17AllocatorDestroy<i32> for p91_move_assignment_empty_allocator_EmptyAlloc_int_ {}
impl Cpp17Allocator for p91_move_assignment_empty_allocator_EmptyAlloc_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut i32 {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut i32, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Constructor<()> for p91_move_assignment_empty_allocator_EmptyAlloc_int_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)>
    for p91_move_assignment_empty_allocator_EmptyAlloc_int_
{
    unsafe fn construct_at(__return: *mut i32, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Alloc_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for p91_move_assignment_empty_allocator_EmptyAlloc_int_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p91_move_assignment_empty_allocator_EmptyAlloc_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const allocations_0);
    std::cell::LazyCell::force(&*&raw const deallocations_1);
    std::cell::LazyCell::force(&*&raw const next_id_2);
    std::cell::LazyCell::force(&*&raw const always_equal_allocations_9);
    std::cell::LazyCell::force(&*&raw const empty_allocations_12);
}
