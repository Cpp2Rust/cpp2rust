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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Cpp17Allocator)]
#[value_type(i32)]
#[is_always_equal]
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Cpp17Allocator)]
#[value_type(f64)]
#[is_always_equal]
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
    CxxVector::push_back_rvalue(
        ((v).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(20))).as_pointer()).bind_rvalue(),
    );
    let mut x: i32 = 0_i32;
    let mut v4: Ptr<CxxVector<i32, TestAllocator_int_>> = (v3).clone();
    object!(v2, (CxxVector<i32, TestAllocator_int_>), |v2| {
        DefaultConstructible::default_constructor((v2.clone()))
    });
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(0))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    x = ((CxxVector::element(((v).clone()).bind_lvalue(), (2_usize)).bind_lvalue())
        .as_pointer()
        .read());
    (CxxVector::element((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_pointer()
        .write(1);
    (CxxVector::element(
        (if true { (v3).clone() } else { (v).clone() }).bind_lvalue(),
        (0_usize),
    )
    .bind_lvalue())
    .as_pointer()
    .write(7);
    (CxxVector::element(((v4).clone()).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_pointer()
        .write(13);
    assert!((x == 6));
    assert!(
        (((CxxVector::front(((v).clone()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 4)
    );
    assert!(
        (((CxxVector::element(((v).clone()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 5)
    );
    assert!(
        (((CxxVector::element(((v).clone()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 6)
    );
    assert!(
        (((CxxVector::back(((v).clone()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 20)
    );
    assert!(
        (((CxxVector::element(((v3).clone()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 7)
    );
    assert!(
        (((CxxVector::element(((v3).clone()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 13)
    );
    CxxVector::push_back_rvalue(
        ((v).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(20))).as_pointer()).bind_rvalue(),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v1, (CxxVector<i32, TestAllocator_int_>), |v1| {
        DefaultConstructible::default_constructor((v1.clone()))
    });
    assert!((CxxVector::size((v1.as_pointer()).bind_lvalue_const()) == 0_usize));
    assert!((CxxVector::empty((v1.as_pointer()).bind_lvalue_const())));
    CxxVector::push_back_rvalue(
        (v1.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    assert!((!(CxxVector::empty((v1.as_pointer()).bind_lvalue_const()))));
    CxxVector::pop_back((v1.as_pointer()).bind_lvalue());
    assert!((CxxVector::empty((v1.as_pointer()).bind_lvalue_const())));
    let mut s1: usize = CxxVector::size((v1.as_pointer()).bind_lvalue_const());
    CxxVector::resize((v1.as_pointer()).bind_lvalue(), (100_usize));
    assert!((CxxVector::size((v1.as_pointer()).bind_lvalue_const()) == 100_usize));
    assert!(
        (((CxxVector::element((v1.as_pointer()).bind_lvalue(), (99_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 0)
    );
    (CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_pointer()
        .write(40);
    (CxxVector::element((v1.as_pointer()).bind_lvalue(), (99_usize)).bind_lvalue())
        .as_pointer()
        .write(50);
    assert!(
        (((CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 40)
    );
    assert!(
        (((CxxVector::element((v1.as_pointer()).bind_lvalue(), (99_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 50)
    );
    object!(v2, (CxxVector<i32, TestAllocator_int_>), |v2| {
        DefaultConstructible::default_constructor((v2.clone()))
    });
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 0_usize));
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 3_usize));
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::erase(
                (v2.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_0,
                    Constructor::constructor(
                        (__tmp_0.as_pointer()),
                        ((temporary!(
                            __tmp_1,
                            (__tmp_1.as_pointer())
                                .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 2)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 3)
    );
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_rvalue(
                (v2.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_2,
                    Constructor::constructor(
                        (__tmp_2.as_pointer()),
                        ((temporary!(
                            __tmp_3,
                            (__tmp_3.as_pointer())
                                .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(100))).as_pointer()).bind_rvalue(),
            ));
        }
    };
    {
        temporary!(__tmp_4: Value<CxxVector<i32, TestAllocator_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4,
                CopyConstructible::copy_constructor(
                    (__tmp_4.as_pointer()),
                    (v2.as_pointer()).bind_lvalue_const()
                )
            );
            copy_0(ParameterObject::bind(__tmp_4.as_pointer()))
        })
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 100)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 2)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 3)
    );
    let mut s2: usize = CxxVector::size((v2.as_pointer()).bind_lvalue_const());
    object!(v3, (CxxVector<i32, TestAllocator_int_>), |v3| {
        Constructor::constructor(
            (v3.clone()),
            (
                (100_usize),
                ((Rc::new(RefCell::new(1))).as_pointer()).bind_lvalue_const(),
            ),
        )
    });
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                assert!(
                    (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (i as usize))
                        .bind_lvalue())
                    .as_pointer()
                    .read())
                        == 1)
                );
            }
            i.prefix_inc();
        }
    }
    object!(v6, (CxxVector<f64, TestAllocator_double_>), |v6| {
        Constructor::constructor(
            (v6.clone()),
            (
                (s2),
                ((Rc::new(RefCell::new(2_f64))).as_pointer()).bind_lvalue_const(),
            ),
        )
    });
    assert!((CxxVector::size((v6.as_pointer()).bind_lvalue_const()) == s2));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < s2) {
            'for_body: {
                assert!(
                    (((CxxVector::element((v6.as_pointer()).bind_lvalue(), (i as usize))
                        .bind_lvalue())
                    .as_pointer()
                    .read())
                        == 2_f64)
                );
            }
            i.prefix_inc();
        }
    }
    let mut p1: Ptr<f64> = CxxVector::data((v6.as_pointer()).bind_lvalue());
    assert!(((p1.read()) == 2_f64));
    let mut p2: Ptr<i32> = CxxVector::data((v3.as_pointer()).bind_lvalue());
    assert!(((p2.read()) == 1));
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1)
    );
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1)
    );
    p2.write((99_f64 as i32));
    assert!(((p2.read()) == 99));
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 99)
    );
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1)
    );
    p2.prefix_inc();
    p2.write(98);
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 99)
    );
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 98)
    );
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    CxxVector::reserve((v3.as_pointer()).bind_lvalue(), (200_usize));
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 200_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    CxxVector::reserve((v3.as_pointer()).bind_lvalue(), (50_usize));
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 200_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    CxxVector::reserve((v3.as_pointer()).bind_lvalue(), (200_usize));
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 200_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    CxxVector::reserve((v3.as_pointer()).bind_lvalue(), (201_usize));
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 201_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    assert!(
        (((CxxVector::back((v2.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 3)
    );
    assert!(
        (((CxxVector::back((v3.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 1)
    );
    assert!(
        (((CxxVector::back((v6.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 2_f64)
    );
    let ref0: Ptr<f64> =
        (CxxVector::back((v6.as_pointer()).bind_lvalue()).bind_lvalue()).as_pointer();
    ref0.write(5_f64);
    assert!(
        (((CxxVector::back((v6.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 5_f64)
    );
    let mut x0: f64 = ((CxxVector::back((v6.as_pointer()).bind_lvalue()).bind_lvalue())
        .as_pointer()
        .read());
    assert!((x0 == 5_f64));
    x0 = 6_f64;
    assert!(
        (((CxxVector::back((v6.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 5_f64)
    );
    let mut idx: i32 = 0;
    assert!(
        (((CxxVector::at((v6.as_pointer()).bind_lvalue(), (idx as usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 2_f64)
    );
    assert!(
        (((CxxVector::at(
            (v6.as_pointer()).bind_lvalue(),
            ((s2).wrapping_sub(1_usize))
        )
        .bind_lvalue())
        .as_pointer()
        .read())
            == 5_f64)
    );
    let ref1: Ptr<f64> = (CxxVector::at(
        (v6.as_pointer()).bind_lvalue(),
        ((s2).wrapping_sub(1_usize)),
    )
    .bind_lvalue())
    .as_pointer();
    {
        ref1.with_mut(|__v| *__v = *__v + 1.5_f64)
    };
    assert!(
        (((CxxVector::at(
            (v6.as_pointer()).bind_lvalue(),
            ((s2).wrapping_sub(1_usize))
        )
        .bind_lvalue())
        .as_pointer()
        .read())
            == 6.5_f64)
    );
    let mut x1: f64 = ((CxxVector::at(
        (v6.as_pointer()).bind_lvalue(),
        ((s2).wrapping_sub(1_usize)),
    )
    .bind_lvalue())
    .as_pointer()
    .read());
    assert!((x1 == 6.5_f64));
    x1 -= 1.5_f64;
    assert!(
        (((CxxVector::at(
            (v6.as_pointer()).bind_lvalue(),
            ((s2).wrapping_sub(1_usize))
        )
        .bind_lvalue())
        .as_pointer()
        .read())
            == 6.5_f64)
    );
    object!(v7, (CxxVector<i32, TestAllocator_int_>), |v7| {
        DefaultConstructible::default_constructor((v7.clone()))
    });
    object!(v8, (CxxVector<i32, TestAllocator_int_>), |v8| {
        DefaultConstructible::default_constructor((v8.clone()))
    });
    CxxVector::push_back_rvalue(
        (v7.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(4))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v7.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(5))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v7.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(6))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v8.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(8))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v8.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(9))).as_pointer()).bind_rvalue(),
    );
    {
        temporary!(__tmp_5: Value<CxxVector<i32, TestAllocator_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_5,
                CopyConstructible::copy_constructor(
                    (__tmp_5.as_pointer()),
                    (v8.as_pointer()).bind_lvalue_const()
                )
            );
            fn_1(
                LvalueRef::bind(v7.as_pointer()),
                ParameterObject::bind(__tmp_5.as_pointer()),
            )
        })
    };
    let src: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u32, 2_u32, 3_u32])));
    object!(v9, (CxxVector<u32>), |v9| {
        temporary!(__tmp_6: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v9.clone()));
            let __pos: Value<RandomAccessIterator<u32>> =
                Rc::new(RefCell::new(CxxVector::end((v9.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v9.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_6 = Rc::new(RefCell::new(src.decay())))).bind_parameter_object(),
                (temporary!(__tmp_7 = Rc::new(RefCell::new(src.decay().offset((3) as isize)))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write((__arg0.read()));
                },
            );
        }
    });
    assert!((CxxVector::size((v9.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((((CxxVector::element((v9.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1_u32)
            && (((CxxVector::element((v9.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 2_u32))
            && (((CxxVector::element((v9.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3_u32))
    );
    object!(v10, (CxxVector<u64>), |v10| {
        temporary!(__tmp_8: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v10.clone()));
            let __pos: Value<RandomAccessIterator<u64>> =
                Rc::new(RefCell::new(CxxVector::end((v10.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v10.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_8 = Rc::new(RefCell::new(src.decay())))).bind_parameter_object(),
                (temporary!(__tmp_9 = Rc::new(RefCell::new(src.decay().offset((3) as isize)))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write(((__arg0.read()) as u64));
                },
            );
        }
    });
    assert!((CxxVector::size((v10.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((((CxxVector::element((v10.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1_u64)
            && (((CxxVector::element((v10.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 2_u64))
            && (((CxxVector::element((v10.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3_u64))
    );
    object!(v11, (CxxVector<i32>), |v11| {
        temporary!(__tmp_10: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v11.clone()));
            let __pos: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(CxxVector::end((v11.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v11.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_10 = Rc::new(RefCell::new(src.decay())))).bind_parameter_object(),
                (temporary!(__tmp_11 = Rc::new(RefCell::new(src.decay().offset((3) as isize)))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write(((__arg0.read()) as i32));
                },
            );
        }
    });
    assert!((CxxVector::size((v11.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((((CxxVector::element((v11.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1)
            && (((CxxVector::element((v11.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 2))
            && (((CxxVector::element((v11.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3))
    );
    let src1: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u32, 2_u32, 3_u32])));
    object!(v12, (CxxVector<u32>), |v12| {
        temporary!(__tmp_12: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v12.clone()));
            let __pos: Value<RandomAccessIterator<u32>> =
                Rc::new(RefCell::new(CxxVector::end((v12.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v12.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_12 = Rc::new(RefCell::new(src1.decay()))))
                    .bind_parameter_object(),
                (temporary!(__tmp_13 = Rc::new(RefCell::new((src1.decay()).to_end()))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write((__arg0.read()));
                },
            );
        }
    });
    assert!((CxxVector::size((v12.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((((CxxVector::element((v12.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1_u32)
            && (((CxxVector::element((v12.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 2_u32))
            && (((CxxVector::element((v12.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3_u32))
    );
    let buf: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        10_u8, 20_u8, 30_u8, 40_u8, 50_u8,
    ])));
    let mut start: Ptr<u8> = buf.decay();
    let mut len: usize = 5_usize;
    object!(v13, (CxxVector<u8>), |v13| {
        temporary!(__tmp_14: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v13.clone()));
            let __pos: Value<RandomAccessIterator<u8>> =
                Rc::new(RefCell::new(CxxVector::end((v13.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v13.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_14 = Rc::new(RefCell::new((start).clone()))))
                    .bind_parameter_object(),
                (temporary!(__tmp_15 = Rc::new(RefCell::new(start.offset((len) as isize)))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write((__arg0.read()));
                },
            );
        }
    });
    assert!((CxxVector::size((v13.as_pointer()).bind_lvalue_const()) == 5_usize));
    assert!(
        (((((CxxVector::element((v13.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read()) as i32)
            == 10)
            && ((((CxxVector::element((v13.as_pointer()).bind_lvalue(), (4_usize)).bind_lvalue())
                .as_pointer()
                .read()) as i32)
                == 50))
    );
    assert!(
        (((s1).wrapping_add(s2)).wrapping_add(
            (((CxxVector::at((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .read()) as usize)
        ) == 103_usize)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
