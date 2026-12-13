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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Cpp17Allocator)]
#[value_type(i32)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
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
    pub unsafe fn allocate(this: *mut Self, mut n: usize) -> *mut i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[((*this).id) as usize]
            .prefix_inc();
        return Box::leak((0..n).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    }
    pub unsafe fn deallocate(this: *mut Self, mut p: *mut i32, mut n: usize) {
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
pub unsafe fn operator_eq_3(a: *const Alloc_int_, b: *const Alloc_int_) -> bool {
    return (((*a).id) == ((*b).id));
}
pub unsafe fn test_4() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 5;
    object!(t, (CxxVector<i32, Alloc_int_>), |t| {
        DefaultConstructible::default_constructor((t))
    });
    CxxVector::push_back_rvalue((&mut t).bind_lvalue(), (&mut (1)).bind_rvalue());
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        temporary!(__tmp_0: Alloc_int_ = ZeroInitialization::zero_init());
        Constructor::constructor(
            (u),
            (
                (&mut t).bind_lvalue_const(),
                (temporary!(__tmp_0, Alloc_int_::constructor_2(&raw mut __tmp_0, 6)))
                    .bind_lvalue_const(),
            ),
        )
    });
    assert!(
        ((CxxVector::size((&mut u).bind_lvalue_const())) == (1_usize))
            && ((*CxxVector::element((&mut u).bind_lvalue(), 0_usize)) == (1))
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
        DefaultConstructible::default_constructor((rv))
    });
    CxxVector::push_back_rvalue((&mut rv).bind_lvalue(), (&mut (1)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut rv).bind_lvalue());
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        temporary!(__tmp_1: Alloc_int_ = ZeroInitialization::zero_init());
        Constructor::constructor(
            (u),
            (
                (&mut rv).bind_rvalue(),
                (temporary!(__tmp_1, Alloc_int_::constructor_2(&raw mut __tmp_1, 7)))
                    .bind_lvalue_const(),
            ),
        )
    });
    assert!(((CxxVector::data((&mut u).bind_lvalue())) == (p)));
    assert!(((*CxxVector::element((&mut u).bind_lvalue(), 0_usize)) == (1)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(7) as usize]) == (1))
    );
}
pub unsafe fn test_6() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 8;
    object!(rv, (CxxVector<i32, Alloc_int_>), |rv| {
        DefaultConstructible::default_constructor((rv))
    });
    CxxVector::push_back_rvalue((&mut rv).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut rv).bind_lvalue(), (&mut (2)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut rv).bind_lvalue());
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        temporary!(__tmp_2: Alloc_int_ = ZeroInitialization::zero_init());
        Constructor::constructor(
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
        (((CxxVector::size((&mut u).bind_lvalue_const())) == (2_usize))
            && ((*CxxVector::element((&mut u).bind_lvalue(), 0_usize)) == (1)))
            && ((*CxxVector::element((&mut u).bind_lvalue(), 1_usize)) == (2))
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
    object!(a, (CxxVector<i32, Alloc_int_>), |a| {
        DefaultConstructible::default_constructor((a))
    });
    CxxVector::push_back_rvalue((&mut a).bind_lvalue(), (&mut (1)).bind_rvalue());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 2;
    object!(b, (CxxVector<i32, Alloc_int_>), |b| {
        DefaultConstructible::default_constructor((b))
    });
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (3)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut b).bind_lvalue());
    {
        MoveAssignable::move_assign((&mut a).bind_lvalue().as_ptr(), (&mut b).bind_rvalue());
        &mut *(&mut a).bind_lvalue().as_ptr()
    };
    assert!(((CxxVector::data((&mut a).bind_lvalue())) != (p)));
    assert!(((CxxVector::size((&mut a).bind_lvalue_const())) == (2_usize)));
    assert!(
        ((*CxxVector::element((&mut a).bind_lvalue(), 0_usize)) == (2))
            && ((*CxxVector::element((&mut a).bind_lvalue(), 1_usize)) == (3))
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
    object!(a, (CxxVector<i32, Alloc_int_>), |a| {
        DefaultConstructible::default_constructor((a))
    });
    CxxVector::push_back_rvalue((&mut a).bind_lvalue(), (&mut (1)).bind_rvalue());
    object!(b, (CxxVector<i32, Alloc_int_>), |b| {
        DefaultConstructible::default_constructor((b))
    });
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (2)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut b).bind_lvalue());
    {
        MoveAssignable::move_assign((&mut a).bind_lvalue().as_ptr(), (&mut b).bind_rvalue());
        &mut *(&mut a).bind_lvalue().as_ptr()
    };
    assert!(((CxxVector::data((&mut a).bind_lvalue())) == (p)));
    assert!(((*CxxVector::element((&mut a).bind_lvalue(), 0_usize)) == (2)));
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Cpp17Allocator)]
#[value_type(i32)]
#[is_always_equal]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    pub id: i32,
}
impl p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    pub unsafe fn allocate(this: *mut Self, mut n: usize) -> *mut i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut always_equal_allocations_9)).prefix_inc();
        return Box::leak((0..n).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    }
    pub unsafe fn deallocate(this: *mut Self, mut p: *mut i32, mut n: usize) {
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
    _a0: *const p90_move_assignment_always_equal_AlwaysEqualAlloc_int_,
    _a1: *const p90_move_assignment_always_equal_AlwaysEqualAlloc_int_,
) -> bool {
    return true;
}
pub unsafe fn test_11() {
    object!(
        a,
        (CxxVector<i32, p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>),
        |a| DefaultConstructible::default_constructor((a))
    );
    CxxVector::push_back_rvalue((&mut a).bind_lvalue(), (&mut (1)).bind_rvalue());
    object!(
        b,
        (CxxVector<i32, p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>),
        |b| DefaultConstructible::default_constructor((b))
    );
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (2)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut b).bind_lvalue());
    {
        MoveAssignable::move_assign((&mut a).bind_lvalue().as_ptr(), (&mut b).bind_rvalue());
        &mut *(&mut a).bind_lvalue().as_ptr()
    };
    assert!(((CxxVector::data((&mut a).bind_lvalue())) == (p)));
    assert!(((*CxxVector::element((&mut a).bind_lvalue(), 0_usize)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut always_equal_allocations_9)) == (2)));
}
pub static mut empty_allocations_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Cpp17Allocator)]
#[value_type(i32)]
#[is_always_equal]
pub struct p91_move_assignment_empty_allocator_EmptyAlloc_int_ {}
impl p91_move_assignment_empty_allocator_EmptyAlloc_int_ {
    pub unsafe fn allocate(this: *mut Self, mut n: usize) -> *mut i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut empty_allocations_12)).prefix_inc();
        return Box::leak((0..n).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    }
    pub unsafe fn deallocate(this: *mut Self, mut p: *mut i32, mut n: usize) {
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
    _a0: *const p91_move_assignment_empty_allocator_EmptyAlloc_int_,
    _a1: *const p91_move_assignment_empty_allocator_EmptyAlloc_int_,
) -> bool {
    return true;
}
pub unsafe fn test_14() {
    object!(
        a,
        (CxxVector<i32, p91_move_assignment_empty_allocator_EmptyAlloc_int_>),
        |a| DefaultConstructible::default_constructor((a))
    );
    CxxVector::push_back_rvalue((&mut a).bind_lvalue(), (&mut (1)).bind_rvalue());
    object!(
        b,
        (CxxVector<i32, p91_move_assignment_empty_allocator_EmptyAlloc_int_>),
        |b| DefaultConstructible::default_constructor((b))
    );
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (2)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut b).bind_lvalue());
    {
        MoveAssignable::move_assign((&mut a).bind_lvalue().as_ptr(), (&mut b).bind_rvalue());
        &mut *(&mut a).bind_lvalue().as_ptr()
    };
    assert!(((CxxVector::data((&mut a).bind_lvalue())) == (p)));
    assert!(((*CxxVector::element((&mut a).bind_lvalue(), 0_usize)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut empty_allocations_12)) == (2)));
}
pub unsafe fn test_15() {
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        temporary!(__tmp_3: Alloc_int_ = ZeroInitialization::zero_init());
        Constructor::constructor(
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
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_4),
                    CxxVector::get_allocator((&mut u).bind_lvalue_const())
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
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_5),
                        CxxVector::get_allocator((&mut u).bind_lvalue_const())
                    )
                );
                temporary!(__tmp_6, Alloc_int_::constructor_2(&raw mut __tmp_6, 7));
                operator_eq_3(&mut __tmp_5, &mut __tmp_6)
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
impl Cpp17EqualityComparable<Alloc_int_, LvalueRef<Const<Alloc_int_>>, LvalueRef<Const<Alloc_int_>>>
    for Alloc_int_
{
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRef<Const<Alloc_int_>>,
        b: LvalueRef<Const<Alloc_int_>>,
    ) {
        let a = (a.as_ptr() as *const Alloc_int_);
        let b = (b.as_ptr() as *const Alloc_int_);
        __return.write(
            ({
                let _a: *const Alloc_int_ = a;
                operator_eq_3(_a, b)
            }),
        );
    }
    unsafe fn is_equal(a: LvalueRef<Const<Alloc_int_>>, b: LvalueRef<Const<Alloc_int_>>) -> bool {
        let a = (a.as_ptr() as *const Alloc_int_);
        let b = (b.as_ptr() as *const Alloc_int_);
        {
            temporary!(__tmp_7: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_7 = ({
                            let _a: *const Alloc_int_ = a;
                            operator_eq_3(_a, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_7))
                });
                __v
            }
        }
    }
}
impl
    Cpp17EqualityComparable<
        p90_move_assignment_always_equal_AlwaysEqualAlloc_int_,
        LvalueRef<Const<p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>>,
        LvalueRef<Const<p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>>,
    > for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_
{
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRef<Const<p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>>,
        b: LvalueRef<Const<p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>>,
    ) {
        let a = (a.as_ptr() as *const p90_move_assignment_always_equal_AlwaysEqualAlloc_int_);
        let b = (b.as_ptr() as *const p90_move_assignment_always_equal_AlwaysEqualAlloc_int_);
        __return.write(
            ({
                let _arg0: *const p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ = a;
                operator_eq_10(_arg0, b)
            }),
        );
    }
    unsafe fn is_equal(
        a: LvalueRef<Const<p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>>,
        b: LvalueRef<Const<p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>>,
    ) -> bool {
        let a = (a.as_ptr() as *const p90_move_assignment_always_equal_AlwaysEqualAlloc_int_);
        let b = (b.as_ptr() as *const p90_move_assignment_always_equal_AlwaysEqualAlloc_int_);
        {
            temporary!(__tmp_8: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_8 = ({
                            let _arg0: *const p90_move_assignment_always_equal_AlwaysEqualAlloc_int_  = a ;
                            operator_eq_10(_arg0, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_8))
                });
                __v
            }
        }
    }
}
impl
    Cpp17EqualityComparable<
        p91_move_assignment_empty_allocator_EmptyAlloc_int_,
        LvalueRef<Const<p91_move_assignment_empty_allocator_EmptyAlloc_int_>>,
        LvalueRef<Const<p91_move_assignment_empty_allocator_EmptyAlloc_int_>>,
    > for p91_move_assignment_empty_allocator_EmptyAlloc_int_
{
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRef<Const<p91_move_assignment_empty_allocator_EmptyAlloc_int_>>,
        b: LvalueRef<Const<p91_move_assignment_empty_allocator_EmptyAlloc_int_>>,
    ) {
        let a = (a.as_ptr() as *const p91_move_assignment_empty_allocator_EmptyAlloc_int_);
        let b = (b.as_ptr() as *const p91_move_assignment_empty_allocator_EmptyAlloc_int_);
        __return.write(
            ({
                let _arg0: *const p91_move_assignment_empty_allocator_EmptyAlloc_int_ = a;
                operator_eq_13(_arg0, b)
            }),
        );
    }
    unsafe fn is_equal(
        a: LvalueRef<Const<p91_move_assignment_empty_allocator_EmptyAlloc_int_>>,
        b: LvalueRef<Const<p91_move_assignment_empty_allocator_EmptyAlloc_int_>>,
    ) -> bool {
        let a = (a.as_ptr() as *const p91_move_assignment_empty_allocator_EmptyAlloc_int_);
        let b = (b.as_ptr() as *const p91_move_assignment_empty_allocator_EmptyAlloc_int_);
        {
            temporary!(__tmp_9: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_9 = ({
                            let _arg0: *const p91_move_assignment_empty_allocator_EmptyAlloc_int_ =
                                a;
                            operator_eq_13(_arg0, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_9))
                });
                __v
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const allocations_0);
    std::cell::LazyCell::force(&*&raw const deallocations_1);
    std::cell::LazyCell::force(&*&raw const next_id_2);
    std::cell::LazyCell::force(&*&raw const always_equal_allocations_9);
    std::cell::LazyCell::force(&*&raw const empty_allocations_12);
}
