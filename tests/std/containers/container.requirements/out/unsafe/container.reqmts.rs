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
pub struct Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__
{
    pub id: i32,
}
impl Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { pub unsafe fn constructor_1 ( this: *mut Self , ) { this.write(<Self as Default>::default()); } pub unsafe fn allocate ( this: *mut Self , mut n : usize , ) -> *mut i32 { (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0)) [ ( ( * this ) . id ) as usize ] .prefix_inc() ;
return Box::leak((0..n ).map(|_| 0_i32).collect::<Box<[i32 ]>>()) .as_mut_ptr() ;
} pub unsafe fn deallocate ( this: *mut Self , mut p : *mut i32 , mut n : usize , ) { (*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_1)) [ ( ( * this ) . id ) as usize ] .prefix_inc() ;
{ let __p = p ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<i32 >()))) } } ;
} }
impl Default for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn default() -> Self { unsafe { Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { id : (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Cpp17Allocator)]
#[value_type(i32)]
#[propagate_on_container_copy_assignment]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__
{
    pub id: i32,
}
impl Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { pub unsafe fn constructor_1 ( this: *mut Self , ) { this.write(<Self as Default>::default()); } pub unsafe fn allocate ( this: *mut Self , mut n : usize , ) -> *mut i32 { (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0)) [ ( ( * this ) . id ) as usize ] .prefix_inc() ;
return Box::leak((0..n ).map(|_| 0_i32).collect::<Box<[i32 ]>>()) .as_mut_ptr() ;
} pub unsafe fn deallocate ( this: *mut Self , mut p : *mut i32 , mut n : usize , ) { (*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_1)) [ ( ( * this ) . id ) as usize ] .prefix_inc() ;
{ let __p = p ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<i32 >()))) } } ;
} }
impl Default for Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn default() -> Self { unsafe { Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { id : (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Cpp17Allocator)]
#[value_type(i32)]
#[propagate_on_container_move_assignment]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__
{
    pub id: i32,
}
impl Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { pub unsafe fn constructor_1 ( this: *mut Self , ) { this.write(<Self as Default>::default()); } pub unsafe fn allocate ( this: *mut Self , mut n : usize , ) -> *mut i32 { (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0)) [ ( ( * this ) . id ) as usize ] .prefix_inc() ;
return Box::leak((0..n ).map(|_| 0_i32).collect::<Box<[i32 ]>>()) .as_mut_ptr() ;
} pub unsafe fn deallocate ( this: *mut Self , mut p : *mut i32 , mut n : usize , ) { (*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_1)) [ ( ( * this ) . id ) as usize ] .prefix_inc() ;
{ let __p = p ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<i32 >()))) } } ;
} }
impl Default for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { fn default() -> Self { unsafe { Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { id : (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) , } } } }
pub unsafe fn operator_eq_3(
    a : *const Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__,
    b : *const Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__,
) -> bool {
    return (((*a).id) == ((*b).id));
}
pub unsafe fn operator_eq_4(
    a : *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__,
    b : *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__,
) -> bool {
    return (((*a).id) == ((*b).id));
}
pub unsafe fn operator_eq_5(
    a : *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__,
    b : *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__,
) -> bool {
    return (((*a).id) == ((*b).id));
}
pub unsafe fn test_6() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 1;
    {
        object!(v, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |v| DefaultConstructible::default_constructor((v)) );
        CxxVector::reserve((&mut v).bind_lvalue(), 4_usize);
        CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
        CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (2)).bind_rvalue());
        CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (3)).bind_rvalue());
        assert!(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(1) as usize])
                == (1))
        );
        assert!(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_1))[(1) as usize])
                == (0))
        );
    }
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_1))[(1) as usize]) == (1))
    );
}
pub unsafe fn test_7() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 2;
    object!(v, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |v| DefaultConstructible::default_constructor((v)) );
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 3;
    object!(w, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |w| CopyConstructible::copy_constructor((w), (& mut v ).bind_lvalue_const()) );
    assert!(((*CxxVector::element((&mut w).bind_lvalue(), 0_usize)) == (1)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(2) as usize]) == (2))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(3) as usize]) == (0))
    );
}
pub unsafe fn test_8() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 4;
    object!(v, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |v| DefaultConstructible::default_constructor((v)) );
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 5;
    object!(w, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |w| MoveConstructible::move_constructor((w), (& mut v ).bind_rvalue()) );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(4) as usize]) == (1))
    );
    CxxVector::push_back_rvalue((&mut w).bind_lvalue(), (&mut (2)).bind_rvalue());
    assert!(
        ((*CxxVector::element((&mut w).bind_lvalue(), 0_usize)) == (1))
            && ((*CxxVector::element((&mut w).bind_lvalue(), 1_usize)) == (2))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(4) as usize]) == (2))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(5) as usize]) == (0))
    );
}
pub unsafe fn test_9() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 6;
    object!(a, (CxxVector<i32, Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |a| DefaultConstructible::default_constructor((a)) );
    CxxVector::push_back_rvalue((&mut a).bind_lvalue(), (&mut (1)).bind_rvalue());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 7;
    object!(b, (CxxVector<i32, Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |b| DefaultConstructible::default_constructor((b)) );
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (3)).bind_rvalue());
    {
        CopyAssignable::copy_assign(
            (&mut a).bind_lvalue().as_ptr(),
            (&mut b).bind_lvalue_const(),
        );
        &mut *(&mut a).bind_lvalue().as_ptr()
    };
    assert!(
        ((*CxxVector::element((&mut a).bind_lvalue(), 0_usize)) == (2))
            && ((*CxxVector::element((&mut a).bind_lvalue(), 1_usize)) == (3))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_1))[(6) as usize]) == (1))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(6) as usize]) == (1))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(7) as usize]) == (3))
    );
}
pub unsafe fn test_10() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 8;
    object!(a, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |a| DefaultConstructible::default_constructor((a)) );
    CxxVector::push_back_rvalue((&mut a).bind_lvalue(), (&mut (1)).bind_rvalue());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 9;
    object!(b, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |b| DefaultConstructible::default_constructor((b)) );
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (3)).bind_rvalue());
    {
        CopyAssignable::copy_assign(
            (&mut a).bind_lvalue().as_ptr(),
            (&mut b).bind_lvalue_const(),
        );
        &mut *(&mut a).bind_lvalue().as_ptr()
    };
    assert!(
        ((*CxxVector::element((&mut a).bind_lvalue(), 0_usize)) == (2))
            && ((*CxxVector::element((&mut a).bind_lvalue(), 1_usize)) == (3))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(8) as usize]) == (2))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_1))[(8) as usize]) == (1))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(9) as usize]) == (2))
    );
}
pub unsafe fn test_11() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 10;
    object!(a, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__> ), |a| DefaultConstructible::default_constructor((a)) );
    CxxVector::push_back_rvalue((&mut a).bind_lvalue(), (&mut (1)).bind_rvalue());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_id_2)) = 11;
    object!(b, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__> ), |b| DefaultConstructible::default_constructor((b)) );
    CxxVector::push_back_rvalue((&mut b).bind_lvalue(), (&mut (2)).bind_rvalue());
    let mut p: *mut i32 = CxxVector::data((&mut b).bind_lvalue());
    {
        MoveAssignable::move_assign((&mut a).bind_lvalue().as_ptr(), (&mut b).bind_rvalue());
        &mut *(&mut a).bind_lvalue().as_ptr()
    };
    assert!(((CxxVector::data((&mut a).bind_lvalue())) == (p)));
    assert!(((*CxxVector::element((&mut a).bind_lvalue(), 0_usize)) == (2)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_1))[(10) as usize]) == (1))
    );
    CxxVector::push_back_rvalue((&mut a).bind_lvalue(), (&mut (3)).bind_rvalue());
    assert!(
        ((*CxxVector::element((&mut a).bind_lvalue(), 0_usize)) == (2))
            && ((*CxxVector::element((&mut a).bind_lvalue(), 1_usize)) == (3))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(10) as usize]) == (1))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(11) as usize]) == (2))
    );
}
pub unsafe fn test_12() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            ((*(({
                let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(
                    &raw mut __r,
                    (temporary!(
                        __tmp_0,
                        (&raw mut __tmp_0)
                            .write(CxxVector::begin_const((&mut v).bind_lvalue_const()))
                    ))
                    .bind_lvalue_const(),
                );
                __r
            })
            .as_ptr() as *const i32))
                == (1))
        )
    };
    {
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_1,
                Addition::addition(
                    (&raw mut __tmp_1),
                    (temporary!(
                        __tmp_2,
                        (&raw mut __tmp_2)
                            .write(CxxVector::begin_const((&mut v).bind_lvalue_const()))
                    ))
                    .bind_lvalue_const(),
                    (&2_isize).bind_lvalue_const()
                )
            ))
            .bind_lvalue_const(),
            (temporary!(
                __tmp_3,
                (&raw mut __tmp_3).write(CxxVector::end_const((&mut v).bind_lvalue_const()))
            ))
            .bind_lvalue_const()
        ))
    };
    object!(empty, (CxxVector<i32>), |empty| {
        DefaultConstructible::default_constructor((empty))
    });
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_4,
                (&raw mut __tmp_4).write(CxxVector::begin_const((&mut empty).bind_lvalue_const()))
            ))
            .bind_lvalue_const(),
            (temporary!(
                __tmp_5,
                (&raw mut __tmp_5).write(CxxVector::end_const((&mut empty).bind_lvalue_const()))
            ))
            .bind_lvalue_const()
        ))
    };
}
pub unsafe fn test_13() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    assert!(
        ((CxxVector::max_size((&mut v).bind_lvalue_const()))
            >= (CxxVector::size((&mut v).bind_lvalue_const())))
    );
    {
        temporary!(__tmp_6: CxxVector<i32> = ZeroInitialization::zero_init());
        assert!(
            ((CxxVector::max_size((&mut v).bind_lvalue_const()))
                == (CxxVector::max_size(
                    (temporary!(
                        __tmp_6,
                        DefaultConstructible::default_constructor((&raw mut __tmp_6))
                    ))
                    .bind_lvalue_const()
                )))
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
    test_6();
    test_7();
    test_8();
    test_9();
    test_10();
    test_11();
    test_12();
    test_13();
    return 0;
}
impl Cpp17EqualityComparable<Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ , LvalueRef<Const<Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>, LvalueRef<Const<Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>> for Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>, b: LvalueRef<Const<Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>, ) { let a = (a.as_ptr() as *const Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ ); let b = (b.as_ptr() as *const Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ ); __return .write ( ( { let _a: *const Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__  = a ; operator_eq_3 ( _a , b , ) } ) ) ;
} unsafe fn is_equal ( a: LvalueRef<Const<Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>, b: LvalueRef<Const<Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>, ) -> bool { let a = (a.as_ptr() as *const Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ ); let b = (b.as_ptr() as *const Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ ); { temporary!(__tmp_7: bool = ZeroInitialization::zero_init());{ let mut __v: bool  = ZeroInitialization::zero_init(); ( { temporary!(__tmp_7 = ( { let _a: *const Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__  = a ; operator_eq_3 ( _a , b , ) } ) ); <bool  as ConvertibleTo<_>>::convert ( &raw mut __v , RvalueRef ::bind ( & mut __tmp_7 , ) ) } ) ;
__v } } } }
impl Cpp17EqualityComparable<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ , LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>, LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>, b: LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>, ) { let a = (a.as_ptr() as *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ ); let b = (b.as_ptr() as *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ ); __return .write ( ( { let _a: *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__  = a ; operator_eq_4 ( _a , b , ) } ) ) ;
} unsafe fn is_equal ( a: LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>, b: LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>, ) -> bool { let a = (a.as_ptr() as *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ ); let b = (b.as_ptr() as *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ ); { temporary!(__tmp_8: bool = ZeroInitialization::zero_init());{ let mut __v: bool  = ZeroInitialization::zero_init(); ( { temporary!(__tmp_8 = ( { let _a: *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__  = a ; operator_eq_4 ( _a , b , ) } ) ); <bool  as ConvertibleTo<_>>::convert ( &raw mut __v , RvalueRef ::bind ( & mut __tmp_8 , ) ) } ) ;
__v } } } }
impl Cpp17EqualityComparable<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ , LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ >>, LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ >>> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ >>, b: LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ >>, ) { let a = (a.as_ptr() as *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ ); let b = (b.as_ptr() as *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ ); __return .write ( ( { let _a: *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__  = a ; operator_eq_5 ( _a , b , ) } ) ) ;
} unsafe fn is_equal ( a: LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ >>, b: LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ >>, ) -> bool { let a = (a.as_ptr() as *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ ); let b = (b.as_ptr() as *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ ); { temporary!(__tmp_9: bool = ZeroInitialization::zero_init());{ let mut __v: bool  = ZeroInitialization::zero_init(); ( { temporary!(__tmp_9 = ( { let _a: *const Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__  = a ; operator_eq_5 ( _a , b , ) } ) ); <bool  as ConvertibleTo<_>>::convert ( &raw mut __v , RvalueRef ::bind ( & mut __tmp_9 , ) ) } ) ;
__v } } } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const allocations_0);
    std::cell::LazyCell::force(&*&raw const deallocations_1);
    std::cell::LazyCell::force(&*&raw const next_id_2);
}
