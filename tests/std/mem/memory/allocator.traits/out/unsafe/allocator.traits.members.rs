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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Alloc_long_ {
    pub id: i32,
}
impl Alloc_long_ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i64 {
        let this = (this.as_ptr() as *mut Alloc_long_);
        let mut a: CxxAllocator<i64> = CxxAllocator::zero_init();
        let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        return <CxxAllocator<i64> as Cpp17Allocator>::allocate((&mut a).bind_lvalue(), (n));
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut i64, mut n: usize) {
        let this = (this.as_ptr() as *mut Alloc_long_);
        let mut a: CxxAllocator<i64> = CxxAllocator::zero_init();
        let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        <CxxAllocator<i64> as Cpp17Allocator>::deallocate((&mut a).bind_lvalue(), (p), (n));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Alloc_long_ {
    fn default() -> Self {
        unsafe { Alloc_long_ { id: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Alloc_int_ptr_ {
    pub id: i32,
}
impl Alloc_int_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Alloc_int_ptr_ {
    fn default() -> Self {
        unsafe { Alloc_int_ptr_ { id: 0 } }
    }
}
pub static mut defaults_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copies_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut destroyed_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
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
        Constructor::construct((v), ((2_usize),))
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
    let mut src: [i32; 3] = [1, 2, 3];
    object!(w, (CxxVector<i64, Alloc_long_>), |w| {
        temporary!(__tmp_0: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *mut i32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((w), ());
            let mut __pos = CxxVector::<i64, Alloc_long_>::end((w).bind_lvalue());
            CxxVector::<i64, Alloc_long_>::insert_iterators(
                (w).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_0 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_1 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_3: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_iterators(
                (&mut w).bind_lvalue(),
                (temporary!(
                    __tmp_2,
                    Constructor::construct(
                        (&raw mut __tmp_2),
                        ((temporary!(
                            __tmp_3,
                            (&raw mut __tmp_3).write(CxxVector::begin((&mut w).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (src.as_mut_ptr())).bind_parameter_object(),
                (&mut (src.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
            ));
        }
    };
    assert!(
        (((((CxxVector::size((&mut w).bind_lvalue_const())) == (5_usize))
            && ((*CxxVector::element((&mut w).bind_lvalue(), (0_usize))) == (1_i64)))
            && ((*CxxVector::element((&mut w).bind_lvalue(), (1_usize))) == (2_i64)))
            && ((*CxxVector::element((&mut w).bind_lvalue(), (4_usize))) == (3_i64)))
    );
}
pub unsafe fn test_6() {
    {
        object!(v, (CxxVector<Counted, Alloc_Counted_>), |v| {
            Constructor::construct((v), ((3_usize),))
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
                as usize))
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
    object!(v, (CxxVector<i32, Alloc_int_>), |v| Constructor::construct(
        (v),
        ((&mut a).bind_lvalue_const(),)
    ));
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
    object!(u, (CxxVector<i32, Alloc_int_>), |u| Constructor::construct(
        (u),
        ((&mut v).bind_lvalue_const(),)
    ));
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct FullAlloc_int_ptr_ {
    pub id: i32,
}
impl FullAlloc_int_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for FullAlloc_int_ptr_ {
    fn default() -> Self {
        unsafe { FullAlloc_int_ptr_ { id: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_construct_member_Input {
    pub p: *mut i32,
}
impl p6_construct_member_Input {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const p6_construct_member_Input);
        return LvalueRef::bind(&mut (*(*this).p));
    }
    pub unsafe fn operator_inc_2(this: LvalueRef<Self>) -> LvalueRef<p6_construct_member_Input> {
        let this = (this.as_ptr() as *mut p6_construct_member_Input);
        (*this).p.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_3(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> p6_construct_member_Input {
        let this = (this.as_ptr() as *mut p6_construct_member_Input);
        let mut old: p6_construct_member_Input = (*this);
        (*this).p.prefix_inc();
        return old;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p6_construct_member_Input>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p6_construct_member_Input);
        let other = (other.as_ptr() as *const p6_construct_member_Input);
        return (((*this).p) == ((*other).p));
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p6_construct_member_Input>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p6_construct_member_Input);
        let other = (other.as_ptr() as *const p6_construct_member_Input);
        return (((*this).p) != ((*other).p));
    }
}
impl IteratorTraits for p6_construct_member_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = *mut i32;
    type IteratorCategory = InputIteratorTag;
}
pub unsafe fn test_11() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        Constructor::construct((v), ())
    });
    CxxVector::reserve((&mut v).bind_lvalue(), (2_usize));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_constructed_9)) = 0;
    let mut x: i32 = 5;
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut x).bind_lvalue_const());
    assert!(((*CxxVector::element((&mut v).bind_lvalue(), (0_usize))) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_constructed_9)) == (1)));
    let mut src: [i32; 3] = [1, 2, 3];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_constructed_9)) = 0;
    object!(w, (CxxVector<i32, FullAlloc_int_>), |w| {
        temporary!(__tmp_5: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_6: *mut i32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((w), ());
            let mut __pos = CxxVector::<i32, FullAlloc_int_>::end((w).bind_lvalue());
            CxxVector::<i32, FullAlloc_int_>::insert_iterators(
                (w).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_5 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_6 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!(
        ((((CxxVector::size((&mut w).bind_lvalue_const())) == (3_usize))
            && ((*CxxVector::element((&mut w).bind_lvalue(), (0_usize))) == (1)))
            && ((*CxxVector::element((&mut w).bind_lvalue(), (2_usize))) == (3)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_constructed_9)) == (3)));
    CxxVector::reserve((&mut w).bind_lvalue(), (8_usize));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_constructed_9)) = 0;
    {
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_iterators(
                (&mut w).bind_lvalue(),
                (temporary!(
                    __tmp_7,
                    Constructor::construct(
                        (&raw mut __tmp_7),
                        ((temporary!(
                            __tmp_8,
                            (&raw mut __tmp_8).write(CxxVector::end((&mut w).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (src.as_mut_ptr())).bind_parameter_object(),
                (&mut (src.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
            ));
        }
    };
    assert!(
        ((((CxxVector::size((&mut w).bind_lvalue_const())) == (5_usize))
            && ((*CxxVector::element((&mut w).bind_lvalue(), (3_usize))) == (1)))
            && ((*CxxVector::element((&mut w).bind_lvalue(), (4_usize))) == (2)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_constructed_9)) == (2)));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_constructed_9)) = 0;
    {
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_iterators(
                (&mut w).bind_lvalue(),
                (temporary!(
                    __tmp_9,
                    Constructor::construct(
                        (&raw mut __tmp_9),
                        ((temporary!(
                            __tmp_10,
                            (&raw mut __tmp_10).write(CxxVector::end((&mut w).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (p6_construct_member_Input {
                    p: src.as_mut_ptr(),
                }))
                    .bind_parameter_object(),
                (&mut (p6_construct_member_Input {
                    p: src.as_mut_ptr().offset((3) as isize),
                }))
                    .bind_parameter_object(),
            ));
        }
    };
    assert!(
        ((((CxxVector::size((&mut w).bind_lvalue_const())) == (8_usize))
            && ((*CxxVector::element((&mut w).bind_lvalue(), (5_usize))) == (1)))
            && ((*CxxVector::element((&mut w).bind_lvalue(), (7_usize))) == (3)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_constructed_9)) == (3)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_construct_member_not_constructible_Point {
    pub x: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_
{}
impl p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut p6_construct_member_not_constructible_Point {
        let this = (this.as_ptr() as *mut p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ );
        return Box::leak(
            (0..n)
                .map(|_| <p6_construct_member_not_constructible_Point>::default())
                .collect::<Box<[p6_construct_member_not_constructible_Point]>>(),
        )
        .as_mut_ptr();
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut p6_construct_member_not_constructible_Point,
        mut n: usize,
    ) {
        let this = (this.as_ptr() as *mut p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ );
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<p6_construct_member_not_constructible_Point>(),
                )))
            }
        };
    }
    pub unsafe fn construct(
        this: LvalueRef<Self>,
        mut p: *mut p6_construct_member_not_constructible_Point,
        mut x: i32,
    ) {
        let this = (this.as_ptr() as *mut p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ );
        (*p).x = x;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_construct_member_not_constructible_PointAlloc_int_ptr_ {}
pub unsafe fn test_12() {
    const _: () = assert!(true, "!std::is_constructible<Point, int &>::value");;
    let mut src: [i32; 3] = [1, 2, 3];
    object!(v, (CxxVector<p6_construct_member_not_constructible_Point, p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_> ), |v| { temporary!(__tmp_11: *mut i32 = ZeroInitialization::zero_init());temporary!(__tmp_12: *mut i32 = ZeroInitialization::zero_init());{Constructor::construct((v), ()); let mut __pos = CxxVector::<p6_construct_member_not_constructible_Point , p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ >::end((v).bind_lvalue()); CxxVector::<p6_construct_member_not_constructible_Point , p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ >::insert_iterators( (v).bind_lvalue(), ParameterObject::bind(&raw mut __pos), (temporary!(__tmp_11 = src .as_mut_ptr() )).bind_parameter_object(), (temporary!(__tmp_12 = src .as_mut_ptr() . offset ( ( 3 ) as isize ) )).bind_parameter_object(), );}  });
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((((*CxxVector::element((&mut v).bind_lvalue(), (0_usize))).x) == (1))
            && (((*CxxVector::element((&mut v).bind_lvalue(), (1_usize))).x) == (2)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), (2_usize))).x) == (3)))
    );
    let mut p: p6_construct_member_not_constructible_Point =
        <p6_construct_member_not_constructible_Point>::default();
    p.x = 4;
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut p).bind_lvalue_const());
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
            && (((*CxxVector::element((&mut v).bind_lvalue(), (0_usize))).x) == (1)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), (3_usize))).x) == (4)))
    );
}
pub unsafe fn test_13() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        Constructor::construct((v), ())
    });
    let mut x: i32 = 5;
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut x).bind_lvalue_const());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_destroyed_10)) = 0;
    CxxVector::pop_back((&mut v).bind_lvalue());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut allocator_destroyed_10)) == (1)));
}
pub unsafe fn test_14() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        Constructor::construct((v), ())
    });
    assert!(((CxxVector::max_size((&mut v).bind_lvalue_const())) == (100_usize)));
}
pub unsafe fn test_15() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        Constructor::construct((v), ())
    });
    object!(u, (CxxVector<i32, FullAlloc_int_>), |u| {
        Constructor::construct((u), ((&mut v).bind_lvalue_const(),))
    });
    {
        temporary!(__tmp_13: FullAlloc_int_ = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_13,
                Constructor::construct(
                    (&raw mut __tmp_13),
                    (CxxVector::get_allocator((&mut u).bind_lvalue_const()),)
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
    test_15();
    return 0;
}
impl Cpp17AllocatorDestroy<Counted> for Alloc_Counted_ {}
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
impl Constructor<()> for Alloc_Counted_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17AllocatorDestroy<i64> for Alloc_long_ {}
impl Cpp17Allocator for Alloc_long_ {
    type ValueType = i64;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut i64 {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut i64, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Cpp17AllocatorConstruct<i64, (LvalueRef<i32>,)> for Alloc_long_ {
    unsafe fn construct_at(__return: *mut i64, a: LvalueRef<Self>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        __return.write(((*args) as i64));
    }
}
impl Constructor<()> for Alloc_long_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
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
impl Cpp17AllocatorDestroy<i32> for Alloc_int_ {}
impl Cpp17AllocatorDestroy<i32> for FullAlloc_int_ {
    unsafe fn destroy(a: LvalueRef<Self>, p: *mut i32) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::destroy(LvalueRef::bind(&raw mut (*a)), p));
    }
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
impl Constructor<()> for FullAlloc_int_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<i32>,)> for FullAlloc_int_ {
    unsafe fn construct(a: LvalueRef<Self>, p: *mut i32, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        &(Self::construct(LvalueRef::bind(&raw mut (*a)), p, LvalueRef::bind(args)));
    }
    unsafe fn construct_at(__return: *mut i32, a: LvalueRef<Self>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        __return.write((*args));
    }
}
impl Cpp17AllocatorDestroy<p6_construct_member_not_constructible_Point > for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { }
impl Cpp17Allocator for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { type ValueType = p6_construct_member_not_constructible_Point ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = FalseType ; type PropagateOnContainerMoveAssignment = FalseType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = TrueType ; unsafe fn allocate ( a: LvalueRef<Self >, n: usize , ) -> *mut p6_construct_member_not_constructible_Point { let a = (a.as_ptr() as *mut Self ); Self :: allocate ( LvalueRef::bind(&raw mut ( * a ) ) , n , ) } unsafe fn deallocate ( a: LvalueRef<Self >, p: *mut p6_construct_member_not_constructible_Point , n: usize , ) { let a = (a.as_ptr() as *mut Self ); & ( Self :: deallocate ( LvalueRef::bind(&raw mut ( * a ) ) , p , n , ) ) ;
} }
impl Cpp17AllocatorConstruct<p6_construct_member_not_constructible_Point , (LvalueRef<i32 >,)> for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { unsafe fn construct ( a: LvalueRef<Self >, p: *mut p6_construct_member_not_constructible_Point , __args: (LvalueRef<i32 >,) ) { let (args,) = __args; let a = (a.as_ptr() as *mut Self ); let args = (args.as_ptr() as *mut i32 ); & ( Self :: construct ( LvalueRef::bind(&raw mut ( * a ) ) , p , ( * args ) , ) ) ;
} }
impl Constructor<()> for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { unsafe fn construct ( __return: *mut Self , __args: () ) { let () = __args; __return .write ( <Self >::default() ) ;
} }
impl Cpp17AllocatorConstruct<Counted, ()> for Alloc_Counted_ {
    unsafe fn construct_at(__return: *mut Counted, a: LvalueRef<Self>, __args: ()) {
        let () = __args;
        let a = (a.as_ptr() as *mut Self);
        Counted::constructor_1(__return);
    }
}
impl Cpp17AllocatorConstruct<Counted, (RvalueRef<Counted>,)> for Alloc_Counted_ {
    unsafe fn construct_at(
        __return: *mut Counted,
        a: LvalueRef<Self>,
        __args: (RvalueRef<Counted>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut Counted);
        Counted::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Cpp17AllocatorConstruct<Counted, (LvalueRef<Const<Counted>>,)> for Alloc_Counted_ {
    unsafe fn construct_at(
        __return: *mut Counted,
        a: LvalueRef<Self>,
        __args: (LvalueRef<Const<Counted>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *const Counted);
        Counted::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Cpp17AllocatorConstruct<i64, (RvalueRef<i64>,)> for Alloc_long_ {
    unsafe fn construct_at(__return: *mut i64, a: LvalueRef<Self>, __args: (RvalueRef<i64>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i64);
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
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for FullAlloc_int_ {
    unsafe fn construct(a: LvalueRef<Self>, p: *mut i32, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        &(Self::construct(LvalueRef::bind(&raw mut (*a)), p, LvalueRef::bind(args)));
    }
    unsafe fn construct_at(__return: *mut i32, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        __return.write((*args));
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for FullAlloc_int_ {
    unsafe fn construct(a: LvalueRef<Self>, p: *mut i32, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *const i32);
        &(Self::construct(LvalueRef::bind(&raw mut (*a)), p, LvalueRef::bind(args)));
    }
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
impl Swappable for p6_construct_member_Input {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for p6_construct_member_Input {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for p6_construct_member_Input {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_2(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for p6_construct_member_Input {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_3(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Cpp17AllocatorConstruct<p6_construct_member_not_constructible_Point , (RvalueRef<p6_construct_member_not_constructible_Point >,)> for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { unsafe fn construct_at ( __return: *mut p6_construct_member_not_constructible_Point , a: LvalueRef<Self >, __args: (RvalueRef<p6_construct_member_not_constructible_Point >,) ) { let (args,) = __args; let a = (a.as_ptr() as *mut Self ); let args = (args.as_ptr() as *mut p6_construct_member_not_constructible_Point ); __return .write ( ( * args ) ) ;
} }
impl Cpp17AllocatorConstruct<p6_construct_member_not_constructible_Point , (LvalueRef<Const<p6_construct_member_not_constructible_Point >>,)> for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { unsafe fn construct_at ( __return: *mut p6_construct_member_not_constructible_Point , a: LvalueRef<Self >, __args: (LvalueRef<Const<p6_construct_member_not_constructible_Point >>,) ) { let (args,) = __args; let a = (a.as_ptr() as *mut Self ); let args = (args.as_ptr() as *const p6_construct_member_not_constructible_Point ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for FullAlloc_int_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Alloc_Counted_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<()> for Counted {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        Counted::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Counted::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        Counted::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Alloc_long_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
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
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p6_construct_member_Input
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p6_construct_member_Input
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_ne(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for p6_construct_member_not_constructible_Point {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p6_construct_member_not_constructible_Point {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for FullAlloc_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Alloc_Counted_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Alloc_long_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p6_construct_member_Input {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for p6_construct_member_not_constructible_PointAlloc_p6_construct_member_not_constructible_Point_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for p6_construct_member_Input {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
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
