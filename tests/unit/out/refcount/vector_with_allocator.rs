extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct TestAllocator_int_ {}
impl TestAllocator_int_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        return Ptr::alloc_array((0..n).map(|_| 0_i32).collect::<Box<[i32]>>());
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i32>, mut _a1: usize) {
        let this = this.as_pointer();
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct TestAllocator_double_ {}
impl TestAllocator_double_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<f64> {
        let this = this.as_pointer();
        return Ptr::alloc_array((0..n).map(|_| 0_f64).collect::<Box<[f64]>>());
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<f64>, mut _a1: usize) {
        let this = this.as_pointer();
        p.delete();
    }
}
pub fn copy_0(copy_vector: ParameterObject<CxxVector<i32, TestAllocator_int_>>) {
    let copy_vector = copy_vector.as_pointer();
}
pub fn fn_1(
    v: LvalueRef<CxxVector<i32, TestAllocator_int_>>,
    v3: ParameterObject<CxxVector<i32, TestAllocator_int_>>,
) {
    let v3 = v3.as_pointer();
    let v = v.as_pointer();
    CxxVector::push_back(
        ((v).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(20))).as_pointer()).bind_rvalue(),
    );
    let mut x: i32 = 0_i32;
    let mut v4: Ptr<CxxVector<i32, TestAllocator_int_>> = (v3).clone();
    object!(mut v2, (CxxVector<i32, TestAllocator_int_>), |v2| {
        CxxVector::construct((v2), ())
    });
    CxxVector::push_back(
        (&mut v2),
        ((Rc::new(RefCell::new(0))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back(
        (&mut v2),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back(
        (&mut v2),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    x = (({ (*v.upgrade().deref()).element((2_usize)) }).read());
    (v2).element((0_usize)).write(1);
    ({
        (*if true { (v3).clone() } else { (v).clone() }
            .upgrade()
            .deref())
        .element((0_usize))
    })
    .write(7);
    ({ (*v4.upgrade().deref()).element((1_usize)) }).write(13);
    assert!((x == 6));
    assert!(((({ (*v.upgrade().deref()).front() }).read()) == 4));
    assert!(((({ (*v.upgrade().deref()).element((1_usize)) }).read()) == 5));
    assert!(((({ (*v.upgrade().deref()).element((2_usize)) }).read()) == 6));
    assert!(((({ (*v.upgrade().deref()).back() }).read()) == 20));
    assert!(((({ (*v3.upgrade().deref()).element((0_usize)) }).read()) == 7));
    assert!(((({ (*v3.upgrade().deref()).element((1_usize)) }).read()) == 13));
    CxxVector::push_back(
        ((v).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(20))).as_pointer()).bind_rvalue(),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v1, (CxxVector<i32, TestAllocator_int_>), |v1| {
        CxxVector::construct((v1), ())
    });
    assert!(((v1).size() == 0_usize));
    assert!(((v1).empty()));
    CxxVector::push_back(
        (&mut v1),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    assert!((!((v1).empty())));
    CxxVector::pop_back((&mut v1));
    assert!(((v1).empty()));
    let mut s1: usize = (v1).size();
    CxxVector::resize((&mut v1), (100_usize));
    assert!(((v1).size() == 100_usize));
    assert!((((v1).element((99_usize)).read()) == 0));
    (v1).element((0_usize)).write(40);
    (v1).element((99_usize)).write(50);
    assert!((((v1).element((0_usize)).read()) == 40));
    assert!((((v1).element((99_usize)).read()) == 50));
    object!(v2, (CxxVector<i32, TestAllocator_int_>), |v2| {
        CxxVector::construct((v2.clone()), ())
    });
    assert!(({ ((*v2.borrow()).size() == 0_usize) }));
    CxxVector::push_back(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    assert!(({ ((*v2.borrow()).size() == 3_usize) }));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase(
            (v2.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    (__tmp_0.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v2.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    assert!(({ ((*v2.borrow()).size() == 2_usize) }));
    assert!(((({ (*v2.borrow()).element((0_usize)) }).read()) == 2));
    assert!(((({ (*v2.borrow()).element((1_usize)) }).read()) == 3));
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v2.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_1,
                Constructor::construct(
                    (__tmp_1.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v2.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(100))).as_pointer()).bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_2: Value<CxxVector<i32, TestAllocator_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2,
                CxxVector::construct(
                    (__tmp_2.as_pointer()),
                    ((v2.as_pointer()).bind_lvalue_const(),)
                )
            );
            copy_0(ParameterObject::bind(__tmp_2.as_pointer()))
        })
    };
    assert!(({ ((*v2.borrow()).size() == 3_usize) }));
    assert!(((({ (*v2.borrow()).element((0_usize)) }).read()) == 100));
    assert!(((({ (*v2.borrow()).element((1_usize)) }).read()) == 2));
    assert!(((({ (*v2.borrow()).element((2_usize)) }).read()) == 3));
    let mut s2: usize = (*v2.borrow()).size();
    object!(mut v3, (CxxVector<i32, TestAllocator_int_>), |v3| {
        CxxVector::construct(
            (v3),
            (
                (100_usize),
                ((Rc::new(RefCell::new(1))).as_pointer()).bind_lvalue_const(),
            ),
        )
    });
    assert!(((v3).size() == 100_usize));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                assert!((((v3).element((i as usize)).read()) == 1));
            }
            i.prefix_inc();
        }
    }
    object!(mut v6, (CxxVector<f64, TestAllocator_double_>), |v6| {
        CxxVector::construct(
            (v6),
            (
                (s2),
                ((Rc::new(RefCell::new(2_f64))).as_pointer()).bind_lvalue_const(),
            ),
        )
    });
    assert!(((v6).size() == s2));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < s2) {
            'for_body: {
                assert!((((v6).element((i as usize)).read()) == 2_f64));
            }
            i.prefix_inc();
        }
    }
    let mut p1: Ptr<f64> = (v6).data();
    assert!(((p1.read()) == 2_f64));
    let mut p2: Ptr<i32> = (v3).data();
    assert!(((p2.read()) == 1));
    assert!((((v3).element((0_usize)).read()) == 1));
    assert!((((v3).element((1_usize)).read()) == 1));
    p2.write((99_f64 as i32));
    assert!(((p2.read()) == 99));
    assert!((((v3).element((0_usize)).read()) == 99));
    assert!((((v3).element((1_usize)).read()) == 1));
    p2.prefix_inc();
    p2.write(98);
    assert!((((v3).element((0_usize)).read()) == 99));
    assert!((((v3).element((1_usize)).read()) == 98));
    assert!(((v3).capacity() == 100_usize));
    assert!(((v3).size() == 100_usize));
    CxxVector::reserve((&mut v3), (200_usize));
    assert!(((v3).capacity() == 200_usize));
    assert!(((v3).size() == 100_usize));
    CxxVector::reserve((&mut v3), (50_usize));
    assert!(((v3).capacity() == 200_usize));
    assert!(((v3).size() == 100_usize));
    CxxVector::reserve((&mut v3), (200_usize));
    assert!(((v3).capacity() == 200_usize));
    assert!(((v3).size() == 100_usize));
    CxxVector::reserve((&mut v3), (201_usize));
    assert!(((v3).capacity() == 201_usize));
    assert!(((v3).size() == 100_usize));
    assert!(((({ (*v2.borrow()).back() }).read()) == 3));
    assert!((((v3).back().read()) == 1));
    assert!((((v6).back().read()) == 2_f64));
    let ref0: Ptr<f64> = (v6).back();
    ref0.write(5_f64);
    assert!((((v6).back().read()) == 5_f64));
    let mut x0: f64 = ((v6).back().read());
    assert!((x0 == 5_f64));
    x0 = 6_f64;
    assert!((((v6).back().read()) == 5_f64));
    let mut idx: i32 = 0;
    assert!((((v6).at((idx as usize)).read()) == 2_f64));
    assert!((((v6).at(((s2).wrapping_sub(1_usize))).read()) == 5_f64));
    let ref1: Ptr<f64> = (v6).at(((s2).wrapping_sub(1_usize)));
    {
        ref1.with_mut(|__v| *__v = *__v + 1.5_f64)
    };
    assert!((((v6).at(((s2).wrapping_sub(1_usize))).read()) == 6.5_f64));
    let mut x1: f64 = ((v6).at(((s2).wrapping_sub(1_usize))).read());
    assert!((x1 == 6.5_f64));
    x1 -= 1.5_f64;
    assert!((((v6).at(((s2).wrapping_sub(1_usize))).read()) == 6.5_f64));
    object!(v7, (CxxVector<i32, TestAllocator_int_>), |v7| {
        CxxVector::construct((v7.clone()), ())
    });
    object!(v8, (CxxVector<i32, TestAllocator_int_>), |v8| {
        CxxVector::construct((v8.clone()), ())
    });
    CxxVector::push_back(
        (v7.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(4))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back(
        (v7.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(5))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back(
        (v7.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(6))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back(
        (v8.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(8))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back(
        (v8.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(9))).as_pointer()).bind_rvalue(),
    );
    {
        temporary!(__tmp_3: Value<CxxVector<i32, TestAllocator_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_3,
                CxxVector::construct(
                    (__tmp_3.as_pointer()),
                    ((v8.as_pointer()).bind_lvalue_const(),)
                )
            );
            fn_1(
                LvalueRef::bind(v7.as_pointer()),
                ParameterObject::bind(__tmp_3.as_pointer()),
            )
        })
    };
    let src: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u32, 2_u32, 3_u32])));
    object!(mut v9, (CxxVector<u32>), |v9| CxxVector::construct_range(
        (v9),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((3) as isize)))).as_pointer())
            .bind_parameter_object(),
        ()
    ));
    assert!(((v9).size() == 3_usize));
    assert!(
        (((((v9).element((0_usize)).read()) == 1_u32)
            && (((v9).element((1_usize)).read()) == 2_u32))
            && (((v9).element((2_usize)).read()) == 3_u32))
    );
    object!(mut v10, (CxxVector<u64>), |v10| CxxVector::construct_range(
        (v10),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((3) as isize)))).as_pointer())
            .bind_parameter_object(),
        ()
    ));
    assert!(((v10).size() == 3_usize));
    assert!(
        (((((v10).element((0_usize)).read()) == 1_u64)
            && (((v10).element((1_usize)).read()) == 2_u64))
            && (((v10).element((2_usize)).read()) == 3_u64))
    );
    object!(mut v11, (CxxVector<i32>), |v11| CxxVector::construct_range(
        (v11),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((3) as isize)))).as_pointer())
            .bind_parameter_object(),
        ()
    ));
    assert!(((v11).size() == 3_usize));
    assert!(
        (((((v11).element((0_usize)).read()) == 1) && (((v11).element((1_usize)).read()) == 2))
            && (((v11).element((2_usize)).read()) == 3))
    );
    let src1: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u32, 2_u32, 3_u32])));
    object!(mut v12, (CxxVector<u32>), |v12| CxxVector::construct_range(
        (v12),
        ((Rc::new(RefCell::new(src1.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((src1.decay()).to_end()))).as_pointer()).bind_parameter_object(),
        ()
    ));
    assert!(((v12).size() == 3_usize));
    assert!(
        (((((v12).element((0_usize)).read()) == 1_u32)
            && (((v12).element((1_usize)).read()) == 2_u32))
            && (((v12).element((2_usize)).read()) == 3_u32))
    );
    let buf: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        10_u8, 20_u8, 30_u8, 40_u8, 50_u8,
    ])));
    let mut start: Ptr<u8> = buf.decay();
    let mut len: usize = 5_usize;
    object!(mut v13, (CxxVector<u8>), |v13| CxxVector::construct_range(
        (v13),
        ((Rc::new(RefCell::new((start).clone()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(start.offset((len) as isize)))).as_pointer())
            .bind_parameter_object(),
        ()
    ));
    assert!(((v13).size() == 5_usize));
    assert!(
        (((((v13).element((0_usize)).read()) as i32) == 10)
            && ((((v13).element((4_usize)).read()) as i32) == 50))
    );
    assert!(
        (((s1).wrapping_add(s2))
            .wrapping_add(((({ (*v2.borrow()).at((0_usize)) }).read()) as usize))
            == 103_usize)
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
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for TestAllocator_int_ {
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Constructor<()> for TestAllocator_int_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17AllocatorConstruct<i32, ()> for TestAllocator_int_ {
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: ()) {
        let () = __args;
        let a = a.as_pointer();
        __return.write(0_i32);
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for TestAllocator_int_ {
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        __return.write((args.read()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for TestAllocator_int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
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
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<f64> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<f64>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Cpp17AllocatorConstruct<f64, (LvalueRef<Const<f64>>,)> for TestAllocator_double_ {
    fn construct_at(__return: Ptr<f64>, a: LvalueRef<Self>, __args: (LvalueRef<Const<f64>>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        __return.write((args.read()));
    }
}
impl Constructor<()> for TestAllocator_double_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for TestAllocator_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for TestAllocator_double_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17AllocatorConstruct<f64, (RvalueRef<f64>,)> for TestAllocator_double_ {
    fn construct_at(__return: Ptr<f64>, a: LvalueRef<Self>, __args: (RvalueRef<f64>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for TestAllocator_double_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
