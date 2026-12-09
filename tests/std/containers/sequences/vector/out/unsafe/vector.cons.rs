#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut allocations_0: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 8] });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Cpp17Allocator,
)]
#[value_type(i32)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct Alloc_int_ {
    pub id: i32,
}
impl Alloc_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i32) {
        (&raw mut (*this).id).write(id);
    }
    pub unsafe fn allocate(this: *mut Self, mut n: usize) -> *mut i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[((*this).id) as usize]
            .prefix_inc();
        return Box::leak((0..n).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    }
    pub unsafe fn deallocate(this: *mut Self, mut p: *mut i32, mut _a1: usize) {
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
comparisons!(
    Alloc_int_,
    is_equal = |__lhs, __rhs| {
        ({
            let _a: *const Alloc_int_ = __lhs;
            operator_eq_1(_a, __rhs)
        })
    },
);
pub unsafe fn operator_eq_1(a: *const Alloc_int_, b: *const Alloc_int_) -> bool {
    return (((*a).id) == ((*b).id));
}
pub unsafe fn test_2() {
    object!(v, (CxxVector<i32, Alloc_int_>), |v| {
        let mut __tmp_0: Alloc_int_ = ZeroInitialization::zero_init();
        Constructor::constructor(
            (v),
            (({
                Alloc_int_::constructor_1(&raw mut __tmp_0, 1);
                &mut __tmp_0
            })
            .bind_lvalue_const(),),
        )
    });
    assert!(CxxVector::empty((&mut v).bind_lvalue_const()));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(1) as usize]) == (0))
    );
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 1).bind_rvalue());
    assert!(((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (1)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(1) as usize]) == (1))
    );
}
pub unsafe fn test_3() {
    object!(v, (CxxVector<i32, Alloc_int_>), |v| {
        let mut __tmp_2: Alloc_int_ = ZeroInitialization::zero_init();
        CxxVector::<i32, Alloc_int_>::constructor_count_allocator(
            (v),
            3_usize,
            ({
                Alloc_int_::constructor_1(&raw mut __tmp_2, 2);
                &mut __tmp_2
            })
            .bind_lvalue_const(),
        )
    });
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (0))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)) == (0)))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 2_usize)) == (0))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(2) as usize]) == (1))
    );
}
pub unsafe fn test_4() {
    object!(v, (CxxVector<i32, Alloc_int_>), |v| {
        let mut __tmp_3: Alloc_int_ = ZeroInitialization::zero_init();
        Constructor::constructor(
            (v),
            (
                3_usize,
                (&mut 5).bind_lvalue_const(),
                ({
                    Alloc_int_::constructor_1(&raw mut __tmp_3, 3);
                    &mut __tmp_3
                })
                .bind_lvalue_const(),
            ),
        )
    });
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (5))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)) == (5)))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 2_usize)) == (5))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(3) as usize]) == (1))
    );
}
pub unsafe fn test_5() {
    let mut src: [i32; 3] = [1, 2, 3];
    object!(v, (CxxVector<i32, Alloc_int_>), |v| {
        let mut __tmp_4: Alloc_int_ = ZeroInitialization::zero_init();
        {
            Constructor::constructor(
                (v),
                (({
                    Alloc_int_::constructor_1(&raw mut __tmp_4, 4);
                    &mut __tmp_4
                })
                .bind_lvalue_const(),),
            );
            CxxVector::<i32, Alloc_int_>::insert_iterators(
                (v).bind_lvalue(),
                CxxVector::<i32, Alloc_int_>::end((v).bind_lvalue()),
                src.as_mut_ptr(),
                src.as_mut_ptr().offset((3) as isize),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write((*__arg0));
                },
            );
        }
    });
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (1))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)) == (2)))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 2_usize)) == (3))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(4) as usize]) != (0))
    );
}
pub unsafe fn test_6() {
    object!(v, (CxxVector<i32, Alloc_int_>), |v| {
        let mut __tmp_5: Alloc_int_ = ZeroInitialization::zero_init();
        Constructor::constructor(
            (v),
            (
                (&mut { CxxInitializerList::new([1, 2]) }).bind_parameter_object(),
                ({
                    Alloc_int_::constructor_1(&raw mut __tmp_5, 5);
                    &mut __tmp_5
                })
                .bind_lvalue_const(),
            ),
        )
    });
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize)));
    assert!(
        ((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (1))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)) == (2))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))[(5) as usize]) == (1))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2();
    test_3();
    test_4();
    test_5();
    test_6();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const allocations_0);
}
