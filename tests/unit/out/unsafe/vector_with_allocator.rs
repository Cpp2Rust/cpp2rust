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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Cpp17Allocator)]
#[value_type(i32)]
#[is_always_equal]
pub struct TestAllocator_int_ {}
impl TestAllocator_int_ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr() as *mut TestAllocator_int_);
        return Box::leak((0..n).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut i32, mut _a1: usize) {
        let this = (this.as_ptr() as *mut TestAllocator_int_);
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Cpp17Allocator)]
#[value_type(f64)]
#[is_always_equal]
pub struct TestAllocator_double_ {}
impl TestAllocator_double_ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut f64 {
        let this = (this.as_ptr() as *mut TestAllocator_double_);
        return Box::leak((0..n).map(|_| 0_f64).collect::<Box<[f64]>>()).as_mut_ptr();
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut f64, mut _a1: usize) {
        let this = (this.as_ptr() as *mut TestAllocator_double_);
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<f64>(),
                )))
            }
        };
    }
}
pub unsafe fn copy_0(copy_vector: ParameterObject<CxxVector<i32, TestAllocator_int_>>) {
    let copy_vector = (copy_vector.as_ptr() as *mut CxxVector<i32, TestAllocator_int_>);
}
pub unsafe fn fn_1(
    v: LvalueRef<CxxVector<i32, TestAllocator_int_>>,
    v3: ParameterObject<CxxVector<i32, TestAllocator_int_>>,
) {
    let v3 = (v3.as_ptr() as *mut CxxVector<i32, TestAllocator_int_>);
    let v = (v.as_ptr() as *mut CxxVector<i32, TestAllocator_int_>);
    CxxVector::push_back_rvalue((v).bind_lvalue(), (&mut (20)).bind_rvalue());
    let mut x: i32 = 0_i32;
    let mut v4: *mut CxxVector<i32, TestAllocator_int_> = (v3);
    object!(v2, (CxxVector<i32, TestAllocator_int_>), |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (0)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (3)).bind_rvalue());
    x = (*((CxxVector::element((v).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr() as *mut i32));
    (*((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
        as *mut i32)) = 1;
    (*((CxxVector::element((if true { (v3) } else { (v) }).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_ptr() as *mut i32)) = 7;
    (*((CxxVector::element((v4).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr() as *mut i32)) =
        13;
    assert!(((x) == (6)));
    assert!(((*((CxxVector::front((v).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)) == (4)));
    assert!(
        ((*((CxxVector::element((v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (5))
    );
    assert!(
        ((*((CxxVector::element((v).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (6))
    );
    assert!(((*((CxxVector::back((v).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)) == (20)));
    assert!(
        ((*((CxxVector::element((v3).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (7))
    );
    assert!(
        ((*((CxxVector::element((v3).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (13))
    );
    CxxVector::push_back_rvalue((v).bind_lvalue(), (&mut (20)).bind_rvalue());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v1, (CxxVector<i32, TestAllocator_int_>), |v1| {
        DefaultConstructible::default_constructor((v1))
    });
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (0_usize)));
    assert!((CxxVector::empty((&mut v1).bind_lvalue_const())));
    CxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut (1)).bind_rvalue());
    assert!((!(CxxVector::empty((&mut v1).bind_lvalue_const()))));
    CxxVector::pop_back((&mut v1).bind_lvalue());
    assert!((CxxVector::empty((&mut v1).bind_lvalue_const())));
    let mut s1: usize = CxxVector::size((&mut v1).bind_lvalue_const());
    CxxVector::resize((&mut v1).bind_lvalue(), (100_usize));
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (100_usize)));
    assert!(
        ((*((CxxVector::element((&mut v1).bind_lvalue(), (99_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (0))
    );
    (*((CxxVector::element((&mut v1).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
        as *mut i32)) = 40;
    (*((CxxVector::element((&mut v1).bind_lvalue(), (99_usize)).bind_lvalue()).as_ptr()
        as *mut i32)) = 50;
    assert!(
        ((*((CxxVector::element((&mut v1).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (40))
    );
    assert!(
        ((*((CxxVector::element((&mut v1).bind_lvalue(), (99_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (50))
    );
    object!(v2, (CxxVector<i32, TestAllocator_int_>), |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (0_usize)));
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (3)).bind_rvalue());
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::erase(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_0,
                    Constructor::constructor(
                        (&raw mut __tmp_0),
                        ((temporary!(
                            __tmp_1,
                            (&raw mut __tmp_1).write(CxxVector::begin((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (2_usize)));
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (2))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (3))
    );
    {
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_rvalue(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_2,
                    Constructor::constructor(
                        (&raw mut __tmp_2),
                        ((temporary!(
                            __tmp_3,
                            (&raw mut __tmp_3).write(CxxVector::begin((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (100)).bind_rvalue(),
            ));
        }
    };
    {
        temporary!(__tmp_4: CxxVector<i32, TestAllocator_int_> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_4,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_4),
                    (&mut v2).bind_lvalue_const()
                )
            );
            copy_0(ParameterObject::bind(&mut __tmp_4))
        })
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (100))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (2))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (3))
    );
    let mut s2: usize = CxxVector::size((&mut v2).bind_lvalue_const());
    object!(v3, (CxxVector<i32, TestAllocator_int_>), |v3| {
        Constructor::constructor((v3), ((100_usize), (&mut (1)).bind_lvalue_const()))
    });
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                assert!(
                    ((*((CxxVector::element((&mut v3).bind_lvalue(), (i as usize)).bind_lvalue())
                        .as_ptr() as *mut i32))
                        == (1))
                );
            }
            i.prefix_inc();
        }
    }
    object!(v6, (CxxVector<f64, TestAllocator_double_>), |v6| {
        Constructor::constructor((v6), ((s2), (&mut (2_f64)).bind_lvalue_const()))
    });
    assert!(((CxxVector::size((&mut v6).bind_lvalue_const())) == (s2)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (s2)) {
            'for_body: {
                assert!(
                    ((*((CxxVector::element((&mut v6).bind_lvalue(), (i as usize)).bind_lvalue())
                        .as_ptr() as *mut f64))
                        == (2_f64))
                );
            }
            i.prefix_inc();
        }
    }
    let mut p1: *const f64 = (CxxVector::data((&mut v6).bind_lvalue())).cast_const();
    assert!(((*p1) == (2_f64)));
    let mut p2: *mut i32 = CxxVector::data((&mut v3).bind_lvalue());
    assert!(((*p2) == (1)));
    assert!(
        ((*((CxxVector::element((&mut v3).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (1))
    );
    assert!(
        ((*((CxxVector::element((&mut v3).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (1))
    );
    (*p2) = (99_f64 as i32);
    assert!(((*p2) == (99)));
    assert!(
        ((*((CxxVector::element((&mut v3).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (99))
    );
    assert!(
        ((*((CxxVector::element((&mut v3).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (1))
    );
    p2.prefix_inc();
    (*p2) = 98;
    assert!(
        ((*((CxxVector::element((&mut v3).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (99))
    );
    assert!(
        ((*((CxxVector::element((&mut v3).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (98))
    );
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (100_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (200_usize));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (50_usize));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (200_usize));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (201_usize));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (201_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    assert!(
        ((*((CxxVector::back((&mut v2).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)) == (3))
    );
    assert!(
        ((*((CxxVector::back((&mut v3).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)) == (1))
    );
    assert!(
        ((*((CxxVector::back((&mut v6).bind_lvalue()).bind_lvalue()).as_ptr() as *mut f64))
            == (2_f64))
    );
    let ref0: *mut f64 =
        ((CxxVector::back((&mut v6).bind_lvalue()).bind_lvalue()).as_ptr() as *mut f64);
    (*ref0) = 5_f64;
    assert!(
        ((*((CxxVector::back((&mut v6).bind_lvalue()).bind_lvalue()).as_ptr() as *mut f64))
            == (5_f64))
    );
    let mut x0: f64 =
        (*((CxxVector::back((&mut v6).bind_lvalue()).bind_lvalue()).as_ptr() as *mut f64));
    assert!(((x0) == (5_f64)));
    x0 = 6_f64;
    assert!(
        ((*((CxxVector::back((&mut v6).bind_lvalue()).bind_lvalue()).as_ptr() as *mut f64))
            == (5_f64))
    );
    let mut idx: i32 = 0;
    assert!(
        ((*((CxxVector::at((&mut v6).bind_lvalue(), (idx as usize)).bind_lvalue()).as_ptr()
            as *mut f64))
            == (2_f64))
    );
    assert!(
        ((*((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).bind_lvalue())
            .as_ptr() as *mut f64))
            == (5_f64))
    );
    let ref1: *mut f64 = ((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize)))
        .bind_lvalue())
    .as_ptr() as *mut f64);
    (*ref1) += 1.5_f64;
    assert!(
        ((*((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).bind_lvalue())
            .as_ptr() as *mut f64))
            == (6.5_f64))
    );
    let mut x1: f64 = (*((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize)))
        .bind_lvalue())
    .as_ptr() as *mut f64));
    assert!(((x1) == (6.5_f64)));
    x1 -= 1.5_f64;
    assert!(
        ((*((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).bind_lvalue())
            .as_ptr() as *mut f64))
            == (6.5_f64))
    );
    object!(v7, (CxxVector<i32, TestAllocator_int_>), |v7| {
        DefaultConstructible::default_constructor((v7))
    });
    object!(v8, (CxxVector<i32, TestAllocator_int_>), |v8| {
        DefaultConstructible::default_constructor((v8))
    });
    CxxVector::push_back_rvalue((&mut v7).bind_lvalue(), (&mut (4)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v7).bind_lvalue(), (&mut (5)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v7).bind_lvalue(), (&mut (6)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v8).bind_lvalue(), (&mut (8)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v8).bind_lvalue(), (&mut (9)).bind_rvalue());
    {
        temporary!(__tmp_5: CxxVector<i32, TestAllocator_int_> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_5,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_5),
                    (&mut v8).bind_lvalue_const()
                )
            );
            fn_1(
                LvalueRef::bind(&mut v7),
                ParameterObject::bind(&mut __tmp_5),
            )
        })
    };
    let mut src: [u32; 3] = [1_u32, 2_u32, 3_u32];
    object!(v9, (CxxVector<u32>), |v9| {
        temporary!(__tmp_6: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v9), ());
            let mut __pos = CxxVector::<u32, CxxAllocator<u32>>::end((v9).bind_lvalue());
            CxxVector::<u32, CxxAllocator<u32>>::insert_iterators(
                (v9).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_6 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_7 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut u32);
                    __return.write((*__arg0));
                },
            );
        }
    });
    assert!(((CxxVector::size((&mut v9).bind_lvalue_const())) == (3_usize)));
    assert!(
        ((((*((CxxVector::element((&mut v9).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut u32))
            == (1_u32))
            && ((*((CxxVector::element((&mut v9).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
                as *mut u32))
                == (2_u32)))
            && ((*((CxxVector::element((&mut v9).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
                as *mut u32))
                == (3_u32)))
    );
    object!(v10, (CxxVector<u64>), |v10| {
        temporary!(__tmp_8: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v10), ());
            let mut __pos = CxxVector::<u64, CxxAllocator<u64>>::end((v10).bind_lvalue());
            CxxVector::<u64, CxxAllocator<u64>>::insert_iterators(
                (v10).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_8 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_9 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut u32);
                    __return.write(((*__arg0) as u64));
                },
            );
        }
    });
    assert!(((CxxVector::size((&mut v10).bind_lvalue_const())) == (3_usize)));
    assert!(
        ((((*((CxxVector::element((&mut v10).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut u64))
            == (1_u64))
            && ((*((CxxVector::element((&mut v10).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
                as *mut u64))
                == (2_u64)))
            && ((*((CxxVector::element((&mut v10).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
                as *mut u64))
                == (3_u64)))
    );
    object!(v11, (CxxVector<i32>), |v11| {
        temporary!(__tmp_10: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_11: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v11), ());
            let mut __pos = CxxVector::<i32, CxxAllocator<i32>>::end((v11).bind_lvalue());
            CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                (v11).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_10 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_11 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut u32);
                    __return.write(((*__arg0) as i32));
                },
            );
        }
    });
    assert!(((CxxVector::size((&mut v11).bind_lvalue_const())) == (3_usize)));
    assert!(
        ((((*((CxxVector::element((&mut v11).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (1))
            && ((*((CxxVector::element((&mut v11).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (2)))
            && ((*((CxxVector::element((&mut v11).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (3)))
    );
    let src1: [u32; 3] = [1_u32, 2_u32, 3_u32];
    object!(v12, (CxxVector<u32>), |v12| {
        temporary!(__tmp_12: *const u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_13: *const u32 = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v12), ());
            let mut __pos = CxxVector::<u32, CxxAllocator<u32>>::end((v12).bind_lvalue());
            CxxVector::<u32, CxxAllocator<u32>>::insert_iterators(
                (v12).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_12 = src1.as_ptr())).bind_parameter_object(),
                (temporary!(__tmp_13 = (src1).as_ptr().add((src1).len()))).bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *const u32);
                    __return.write((*__arg0));
                },
            );
        }
    });
    assert!(((CxxVector::size((&mut v12).bind_lvalue_const())) == (3_usize)));
    assert!(
        ((((*((CxxVector::element((&mut v12).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut u32))
            == (1_u32))
            && ((*((CxxVector::element((&mut v12).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
                as *mut u32))
                == (2_u32)))
            && ((*((CxxVector::element((&mut v12).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
                as *mut u32))
                == (3_u32)))
    );
    let mut buf: [u8; 5] = [10_u8, 20_u8, 30_u8, 40_u8, 50_u8];
    let mut start: *const u8 = (buf.as_mut_ptr()).cast_const();
    let mut len: usize = 5_usize;
    object!(v13, (CxxVector<u8>), |v13| {
        temporary!(__tmp_14: *const u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_15: *const u8 = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v13), ());
            let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end((v13).bind_lvalue());
            CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                (v13).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_14 = start)).bind_parameter_object(),
                (temporary!(__tmp_15 = start.offset((len) as isize))).bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *const u8);
                    __return.write((*__arg0));
                },
            );
        }
    });
    assert!(((CxxVector::size((&mut v13).bind_lvalue_const())) == (5_usize)));
    assert!(
        ((((*((CxxVector::element((&mut v13).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut u8)) as i32)
            == (10))
            && (((*((CxxVector::element((&mut v13).bind_lvalue(), (4_usize)).bind_lvalue()).as_ptr()
                as *mut u8)) as i32)
                == (50)))
    );
    assert!(
        ((((s1).wrapping_add(s2)).wrapping_add(
            ((*((CxxVector::at((&mut v2).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
                as *mut i32)) as usize)
        )) == (103_usize))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
