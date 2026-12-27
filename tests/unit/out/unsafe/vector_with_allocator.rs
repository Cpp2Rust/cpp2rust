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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct TestAllocator_int_ {
    __empty: u8,
}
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct TestAllocator_double_ {
    __empty: u8,
}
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
    CxxVector::push_back((v).bind_lvalue(), (&mut (20)).bind_rvalue());
    let mut x: i32 = 0_i32;
    let mut v4: *mut CxxVector<i32, TestAllocator_int_> = (v3);
    object!(v2, (CxxVector<i32, TestAllocator_int_>), |v2| {
        Constructor::construct((v2), ())
    });
    CxxVector::push_back((&mut v2).bind_lvalue(), (&mut (0)).bind_rvalue());
    CxxVector::push_back((&mut v2).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back((&mut v2).bind_lvalue(), (&mut (3)).bind_rvalue());
    x = (*(*v).element((2_usize)));
    (*(v2).element((0_usize))) = 1;
    (*(*if true { (v3) } else { (v) }).element((0_usize))) = 7;
    (*(*v4).element((1_usize))) = 13;
    assert!(((x) == (6)));
    assert!(((*(*v).front()) == (4)));
    assert!(((*(*v).element((1_usize))) == (5)));
    assert!(((*(*v).element((2_usize))) == (6)));
    assert!(((*(*v).back()) == (20)));
    assert!(((*(*v3).element((0_usize))) == (7)));
    assert!(((*(*v3).element((1_usize))) == (13)));
    CxxVector::push_back((v).bind_lvalue(), (&mut (20)).bind_rvalue());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v1, (CxxVector<i32, TestAllocator_int_>), |v1| {
        Constructor::construct((v1), ())
    });
    assert!((((v1).size()) == (0_usize)));
    assert!(((v1).empty()));
    CxxVector::push_back((&mut v1).bind_lvalue(), (&mut (1)).bind_rvalue());
    assert!((!((v1).empty())));
    CxxVector::pop_back((&mut v1).bind_lvalue());
    assert!(((v1).empty()));
    let mut s1: usize = (v1).size();
    CxxVector::resize((&mut v1).bind_lvalue(), (100_usize));
    assert!((((v1).size()) == (100_usize)));
    assert!(((*(v1).element((99_usize))) == (0)));
    (*(v1).element((0_usize))) = 40;
    (*(v1).element((99_usize))) = 50;
    assert!(((*(v1).element((0_usize))) == (40)));
    assert!(((*(v1).element((99_usize))) == (50)));
    object!(v2, (CxxVector<i32, TestAllocator_int_>), |v2| {
        Constructor::construct((v2), ())
    });
    assert!((((v2).size()) == (0_usize)));
    CxxVector::push_back((&mut v2).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back((&mut v2).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back((&mut v2).bind_lvalue(), (&mut (3)).bind_rvalue());
    assert!((((v2).size()) == (3_usize)));
    {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    (&raw mut __tmp_0),
                    ((&mut ((v2).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    assert!((((v2).size()) == (2_usize)));
    assert!(((*(v2).element((0_usize))) == (2)));
    assert!(((*(v2).element((1_usize))) == (3)));
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_1,
                Constructor::construct(
                    (&raw mut __tmp_1),
                    ((&mut ((v2).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (100)).bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_2: CxxVector<i32, TestAllocator_int_> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_2,
                Constructor::construct((&raw mut __tmp_2), ((&mut v2).bind_lvalue_const(),))
            );
            copy_0(ParameterObject::bind(&mut __tmp_2))
        })
    };
    assert!((((v2).size()) == (3_usize)));
    assert!(((*(v2).element((0_usize))) == (100)));
    assert!(((*(v2).element((1_usize))) == (2)));
    assert!(((*(v2).element((2_usize))) == (3)));
    let mut s2: usize = (v2).size();
    object!(v3, (CxxVector<i32, TestAllocator_int_>), |v3| {
        Constructor::construct((v3), ((100_usize), (&mut (1)).bind_lvalue_const()))
    });
    assert!((((v3).size()) == (100_usize)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                assert!(((*(v3).element((i as usize))) == (1)));
            }
            i.prefix_inc();
        }
    }
    object!(v6, (CxxVector<f64, TestAllocator_double_>), |v6| {
        Constructor::construct((v6), ((s2), (&mut (2_f64)).bind_lvalue_const()))
    });
    assert!((((v6).size()) == (s2)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (s2)) {
            'for_body: {
                assert!(((*(v6).element((i as usize))) == (2_f64)));
            }
            i.prefix_inc();
        }
    }
    let mut p1: *const f64 = ((v6).data()).cast_const();
    assert!(((*p1) == (2_f64)));
    let mut p2: *mut i32 = (v3).data();
    assert!(((*p2) == (1)));
    assert!(((*(v3).element((0_usize))) == (1)));
    assert!(((*(v3).element((1_usize))) == (1)));
    (*p2) = (99_f64 as i32);
    assert!(((*p2) == (99)));
    assert!(((*(v3).element((0_usize))) == (99)));
    assert!(((*(v3).element((1_usize))) == (1)));
    p2.prefix_inc();
    (*p2) = 98;
    assert!(((*(v3).element((0_usize))) == (99)));
    assert!(((*(v3).element((1_usize))) == (98)));
    assert!((((v3).capacity()) == (100_usize)));
    assert!((((v3).size()) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (200_usize));
    assert!((((v3).capacity()) == (200_usize)));
    assert!((((v3).size()) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (50_usize));
    assert!((((v3).capacity()) == (200_usize)));
    assert!((((v3).size()) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (200_usize));
    assert!((((v3).capacity()) == (200_usize)));
    assert!((((v3).size()) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (201_usize));
    assert!((((v3).capacity()) == (201_usize)));
    assert!((((v3).size()) == (100_usize)));
    assert!(((*(v2).back()) == (3)));
    assert!(((*(v3).back()) == (1)));
    assert!(((*(v6).back()) == (2_f64)));
    let ref0: *mut f64 = &mut *(v6).back();
    (*ref0) = 5_f64;
    assert!(((*(v6).back()) == (5_f64)));
    let mut x0: f64 = (*(v6).back());
    assert!(((x0) == (5_f64)));
    x0 = 6_f64;
    assert!(((*(v6).back()) == (5_f64)));
    let mut idx: i32 = 0;
    assert!(((*(v6).at((idx as usize))) == (2_f64)));
    assert!(((*(v6).at(((s2).wrapping_sub(1_usize)))) == (5_f64)));
    let ref1: *mut f64 = &mut *(v6).at(((s2).wrapping_sub(1_usize)));
    (*ref1) += 1.5_f64;
    assert!(((*(v6).at(((s2).wrapping_sub(1_usize)))) == (6.5_f64)));
    let mut x1: f64 = (*(v6).at(((s2).wrapping_sub(1_usize))));
    assert!(((x1) == (6.5_f64)));
    x1 -= 1.5_f64;
    assert!(((*(v6).at(((s2).wrapping_sub(1_usize)))) == (6.5_f64)));
    object!(v7, (CxxVector<i32, TestAllocator_int_>), |v7| {
        Constructor::construct((v7), ())
    });
    object!(v8, (CxxVector<i32, TestAllocator_int_>), |v8| {
        Constructor::construct((v8), ())
    });
    CxxVector::push_back((&mut v7).bind_lvalue(), (&mut (4)).bind_rvalue());
    CxxVector::push_back((&mut v7).bind_lvalue(), (&mut (5)).bind_rvalue());
    CxxVector::push_back((&mut v7).bind_lvalue(), (&mut (6)).bind_rvalue());
    CxxVector::push_back((&mut v8).bind_lvalue(), (&mut (8)).bind_rvalue());
    CxxVector::push_back((&mut v8).bind_lvalue(), (&mut (9)).bind_rvalue());
    {
        temporary!(__tmp_3: CxxVector<i32, TestAllocator_int_> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_3,
                Constructor::construct((&raw mut __tmp_3), ((&mut v8).bind_lvalue_const(),))
            );
            fn_1(
                LvalueRef::bind(&mut v7),
                ParameterObject::bind(&mut __tmp_3),
            )
        })
    };
    let mut src: [u32; 3] = [1_u32, 2_u32, 3_u32];
    object!(v9, (CxxVector<u32>), |v9| {
        temporary!(__tmp_4: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v9), ());
            let mut __pos = (*(v9)).end();
            CxxVector::<u32, CxxAllocator<u32>>::insert_iterators(
                (v9).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_4 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_5 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!((((v9).size()) == (3_usize)));
    assert!(
        ((((*(v9).element((0_usize))) == (1_u32)) && ((*(v9).element((1_usize))) == (2_u32)))
            && ((*(v9).element((2_usize))) == (3_u32)))
    );
    object!(v10, (CxxVector<u64>), |v10| {
        temporary!(__tmp_6: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v10), ());
            let mut __pos = (*(v10)).end();
            CxxVector::<u64, CxxAllocator<u64>>::insert_iterators(
                (v10).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_6 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_7 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!((((v10).size()) == (3_usize)));
    assert!(
        ((((*(v10).element((0_usize))) == (1_u64)) && ((*(v10).element((1_usize))) == (2_u64)))
            && ((*(v10).element((2_usize))) == (3_u64)))
    );
    object!(v11, (CxxVector<i32>), |v11| {
        temporary!(__tmp_8: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v11), ());
            let mut __pos = (*(v11)).end();
            CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                (v11).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_8 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_9 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!((((v11).size()) == (3_usize)));
    assert!(
        ((((*(v11).element((0_usize))) == (1)) && ((*(v11).element((1_usize))) == (2)))
            && ((*(v11).element((2_usize))) == (3)))
    );
    let src1: [u32; 3] = [1_u32, 2_u32, 3_u32];
    object!(v12, (CxxVector<u32>), |v12| {
        temporary!(__tmp_10: *const u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_11: *const u32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v12), ());
            let mut __pos = (*(v12)).end();
            CxxVector::<u32, CxxAllocator<u32>>::insert_iterators(
                (v12).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_10 = src1.as_ptr())).bind_parameter_object(),
                (temporary!(__tmp_11 = (src1).as_ptr().add((src1).len()))).bind_parameter_object(),
            );
        }
    });
    assert!((((v12).size()) == (3_usize)));
    assert!(
        ((((*(v12).element((0_usize))) == (1_u32)) && ((*(v12).element((1_usize))) == (2_u32)))
            && ((*(v12).element((2_usize))) == (3_u32)))
    );
    let mut buf: [u8; 5] = [10_u8, 20_u8, 30_u8, 40_u8, 50_u8];
    let mut start: *const u8 = (buf.as_mut_ptr()).cast_const();
    let mut len: usize = 5_usize;
    object!(v13, (CxxVector<u8>), |v13| {
        temporary!(__tmp_12: *const u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_13: *const u8 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v13), ());
            let mut __pos = (*(v13)).end();
            CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                (v13).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_12 = start)).bind_parameter_object(),
                (temporary!(__tmp_13 = start.offset((len) as isize))).bind_parameter_object(),
            );
        }
    });
    assert!((((v13).size()) == (5_usize)));
    assert!(
        ((((*(v13).element((0_usize))) as i32) == (10))
            && (((*(v13).element((4_usize))) as i32) == (50)))
    );
    assert!(
        ((((s1).wrapping_add(s2)).wrapping_add(((*(v2).at((0_usize))) as usize))) == (103_usize))
    );
    return 0;
}
impl Cpp17AllocatorDestroy<i32> for TestAllocator_int_ {}
impl Cpp17Allocator for TestAllocator_int_ {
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
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for TestAllocator_int_ {
    unsafe fn construct_at(__return: *mut i32, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        __return.write((*args));
    }
}
impl Constructor<()> for TestAllocator_int_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17AllocatorConstruct<i32, ()> for TestAllocator_int_ {
    unsafe fn construct_at(__return: *mut i32, a: LvalueRef<Self>, __args: ()) {
        let () = __args;
        let a = (a.as_ptr() as *mut Self);
        __return.write(0_i32);
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for TestAllocator_int_ {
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
impl Constructor<(LvalueRef<Const<Self>>,)> for TestAllocator_int_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Cpp17AllocatorDestroy<f64> for TestAllocator_double_ {}
impl Cpp17Allocator for TestAllocator_double_ {
    type ValueType = f64;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut f64 {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut f64, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Cpp17AllocatorConstruct<f64, (LvalueRef<Const<f64>>,)> for TestAllocator_double_ {
    unsafe fn construct_at(
        __return: *mut f64,
        a: LvalueRef<Self>,
        __args: (LvalueRef<Const<f64>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *const f64);
        __return.write((*args));
    }
}
impl Constructor<()> for TestAllocator_double_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for TestAllocator_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for TestAllocator_double_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Cpp17AllocatorConstruct<f64, (RvalueRef<f64>,)> for TestAllocator_double_ {
    unsafe fn construct_at(__return: *mut f64, a: LvalueRef<Self>, __args: (RvalueRef<f64>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut f64);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for TestAllocator_double_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
