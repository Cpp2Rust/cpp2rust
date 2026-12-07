extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(1)]
pub struct TestAllocator_int_ {}
impl TestAllocator_int_ {
    pub fn allocate(this: Ptr<Self>, mut n: usize) -> Ptr<i32> {
        return Ptr::alloc_array((0..n).map(|_| 0_i32).collect::<Box<[i32]>>());
    }
    pub fn deallocate(this: Ptr<Self>, mut p: Ptr<i32>, mut _a1: usize) {
        p.delete();
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(1)]
pub struct TestAllocator_double_ {}
impl TestAllocator_double_ {
    pub fn allocate(this: Ptr<Self>, mut n: usize) -> Ptr<f64> {
        return Ptr::alloc_array((0..n).map(|_| 0_f64).collect::<Box<[f64]>>());
    }
    pub fn deallocate(this: Ptr<Self>, mut p: Ptr<f64>, mut _a1: usize) {
        p.delete();
    }
}
pub fn copy_0(copy_vector: CxxVector<i32, TestAllocator_int_>) {
    let copy_vector: Value<CxxVector<i32, TestAllocator_int_>> = Rc::new(RefCell::new(copy_vector));
}
pub fn fn_1(v: Ptr<CxxVector<i32, TestAllocator_int_>>, v3: CxxVector<i32, TestAllocator_int_>) {
    let v3: Value<CxxVector<i32, TestAllocator_int_>> = Rc::new(RefCell::new(v3));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(20));
        CxxVector::push_back_rvalue(
            ((v).clone()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_0.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    let mut x: i32 = 0_i32;
    let mut v4: Ptr<CxxVector<i32, TestAllocator_int_>> = (v3.as_pointer());
    let v2: Value<CxxVector<i32, TestAllocator_int_>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , TestAllocator_int_ >);
        move_constructed(&__v.as_pointer())
    }));
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(0));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_1.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_2.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_3.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    x = (CxxVector::element(
        ((v).clone()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        2_usize,
    )
    .read());
    CxxVector::element(
        (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        0_usize,
    )
    .write(1);
    CxxVector::element(
        (if true { (v3.as_pointer()) } else { (v).clone() })
            .bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        0_usize,
    )
    .write(7);
    CxxVector::element(
        ((v4).clone()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        1_usize,
    )
    .write(13);
    assert!((x == 6));
    assert!(
        ((CxxVector::front(((v).clone()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>())
            .read())
            == 4)
    );
    assert!(
        ((CxxVector::element(
            ((v).clone()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            1_usize
        )
        .read())
            == 5)
    );
    assert!(
        ((CxxVector::element(
            ((v).clone()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            2_usize
        )
        .read())
            == 6)
    );
    assert!(
        ((CxxVector::back(((v).clone()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>())
            .read())
            == 20)
    );
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            0_usize
        )
        .read())
            == 7)
    );
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            1_usize
        )
        .read())
            == 13)
    );
    ({
        let __tmp_4: Value<i32> = Rc::new(RefCell::new(20));
        CxxVector::push_back_rvalue(
            ((v).clone()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_4.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v1: Value<CxxVector<i32, TestAllocator_int_>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , TestAllocator_int_ >);
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 0_usize)
    );
    assert!(CxxVector::empty(
        (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
    ));
    ({
        let __tmp_5: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_5.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    assert!(
        !(CxxVector::empty(
            (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ))
    );
    CxxVector::pop_back((v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>());
    assert!(CxxVector::empty(
        (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
    ));
    let mut s1: usize = CxxVector::size(
        (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>(),
    );
    CxxVector::resize(
        (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        100_usize,
    );
    assert!(
        (CxxVector::size(
            (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 100_usize)
    );
    assert!(
        ((CxxVector::element(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            99_usize
        )
        .read())
            == 0)
    );
    CxxVector::element(
        (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        0_usize,
    )
    .write(40);
    CxxVector::element(
        (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        99_usize,
    )
    .write(50);
    assert!(
        ((CxxVector::element(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            0_usize
        )
        .read())
            == 40)
    );
    assert!(
        ((CxxVector::element(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            99_usize
        )
        .read())
            == 50)
    );
    let v2: Value<CxxVector<i32, TestAllocator_int_>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , TestAllocator_int_ >);
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 0_usize)
    );
    ({
        let __tmp_6: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_6.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_7: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_7.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_8: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_8.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 3_usize)
    );
    CxxVector::erase(
        (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        <RandomAccessIterator<i32>>::from(CxxVector::begin(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        )),
    );
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 2_usize)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            0_usize
        )
        .read())
            == 2)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            1_usize
        )
        .read())
            == 3)
    );
    ({
        let __tmp_9: Value<i32> = Rc::new(RefCell::new(100));
        CxxVector::insert_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            <RandomAccessIterator<i32>>::from(CxxVector::begin(
                (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            )),
            (__tmp_9.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        copy_0({
            object!(__v, CxxVector<i32 , TestAllocator_int_ >, |__this| CopyConstructible::copy_constructor( __this, (v2 .as_pointer() ).bind::<LvalueRef<Const<CxxVector<i32 , TestAllocator_int_ >>>>() ));
            move_constructed(&__v.as_pointer())
        })
    });
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 3_usize)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            0_usize
        )
        .read())
            == 100)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            1_usize
        )
        .read())
            == 2)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            2_usize
        )
        .read())
            == 3)
    );
    let mut s2: usize = CxxVector::size(
        (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>(),
    );
    let v3: Value<CxxVector<i32, TestAllocator_int_>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , TestAllocator_int_ >, |__this| Constructor::constructor( __this, (100_usize , (Rc::new(RefCell::new(1 )).as_pointer()).bind::<LvalueRef<Const<i32 >>>()) ));
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 100_usize)
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                assert!(
                    ((CxxVector::element(
                        (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
                        (i as usize)
                    )
                    .read())
                        == 1)
                );
            }
            i.prefix_inc();
        }
    }
    let v6: Value<CxxVector<f64, TestAllocator_double_>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<f64 , TestAllocator_double_ >, |__this| Constructor::constructor( __this, (s2 , (Rc::new(RefCell::new(2_f64 )).as_pointer()).bind::<LvalueRef<Const<f64 >>>()) ));
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v6.as_pointer()).bind::<LvalueRef<Const<CxxVector<f64, TestAllocator_double_>>>>()
        ) == s2)
    );
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < s2) {
            'for_body: {
                assert!(
                    ((CxxVector::element(
                        (v6.as_pointer())
                            .bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>(),
                        (i as usize)
                    )
                    .read())
                        == 2_f64)
                );
            }
            i.prefix_inc();
        }
    }
    let mut p1: Ptr<f64> = CxxVector::data(
        (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>(),
    );
    assert!(((p1.read()) == 2_f64));
    let mut p2: Ptr<i32> =
        CxxVector::data((v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>());
    assert!(((p2.read()) == 1));
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            0_usize
        )
        .read())
            == 1)
    );
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            1_usize
        )
        .read())
            == 1)
    );
    p2.write((99_f64 as i32));
    assert!(((p2.read()) == 99));
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            0_usize
        )
        .read())
            == 99)
    );
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            1_usize
        )
        .read())
            == 1)
    );
    p2.prefix_inc();
    p2.write(98);
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            0_usize
        )
        .read())
            == 99)
    );
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            1_usize
        )
        .read())
            == 98)
    );
    assert!(
        (CxxVector::capacity(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 100_usize)
    );
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 100_usize)
    );
    CxxVector::reserve(
        (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        200_usize,
    );
    assert!(
        (CxxVector::capacity(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 200_usize)
    );
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 100_usize)
    );
    CxxVector::reserve(
        (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        50_usize,
    );
    assert!(
        (CxxVector::capacity(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 200_usize)
    );
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 100_usize)
    );
    CxxVector::reserve(
        (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        200_usize,
    );
    assert!(
        (CxxVector::capacity(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 200_usize)
    );
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 100_usize)
    );
    CxxVector::reserve(
        (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
        201_usize,
    );
    assert!(
        (CxxVector::capacity(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 201_usize)
    );
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, TestAllocator_int_>>>>()
        ) == 100_usize)
    );
    assert!(
        ((CxxVector::back(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>()
        )
        .read())
            == 3)
    );
    assert!(
        ((CxxVector::back(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>()
        )
        .read())
            == 1)
    );
    assert!(
        ((CxxVector::back(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>()
        )
        .read())
            == 2_f64)
    );
    let ref0: Ptr<f64> = CxxVector::back(
        (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>(),
    );
    ref0.write(5_f64);
    assert!(
        ((CxxVector::back(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>()
        )
        .read())
            == 5_f64)
    );
    let mut x0: f64 = (CxxVector::back(
        (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>(),
    )
    .read());
    assert!((x0 == 5_f64));
    x0 = 6_f64;
    assert!(
        ((CxxVector::back(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>()
        )
        .read())
            == 5_f64)
    );
    let mut idx: i32 = 0;
    assert!(
        ((CxxVector::at(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>(),
            (idx as usize)
        )
        .read())
            == 2_f64)
    );
    assert!(
        ((CxxVector::at(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>(),
            (s2).wrapping_sub(1_usize)
        )
        .read())
            == 5_f64)
    );
    let ref1: Ptr<f64> = CxxVector::at(
        (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>(),
        (s2).wrapping_sub(1_usize),
    );
    {
        ref1.with_mut(|__v| *__v = *__v + 1.5_f64)
    };
    assert!(
        ((CxxVector::at(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>(),
            (s2).wrapping_sub(1_usize)
        )
        .read())
            == 6.5_f64)
    );
    let mut x1: f64 = (CxxVector::at(
        (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>(),
        (s2).wrapping_sub(1_usize),
    )
    .read());
    assert!((x1 == 6.5_f64));
    x1 -= 1.5_f64;
    assert!(
        ((CxxVector::at(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, TestAllocator_double_>>>(),
            (s2).wrapping_sub(1_usize)
        )
        .read())
            == 6.5_f64)
    );
    let v7: Value<CxxVector<i32, TestAllocator_int_>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , TestAllocator_int_ >);
        move_constructed(&__v.as_pointer())
    }));
    let v8: Value<CxxVector<i32, TestAllocator_int_>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , TestAllocator_int_ >);
        move_constructed(&__v.as_pointer())
    }));
    ({
        let __tmp_10: Value<i32> = Rc::new(RefCell::new(4));
        CxxVector::push_back_rvalue(
            (v7.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_10.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_11: Value<i32> = Rc::new(RefCell::new(5));
        CxxVector::push_back_rvalue(
            (v7.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_11.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_12: Value<i32> = Rc::new(RefCell::new(6));
        CxxVector::push_back_rvalue(
            (v7.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_12.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_13: Value<i32> = Rc::new(RefCell::new(8));
        CxxVector::push_back_rvalue(
            (v8.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_13.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_14: Value<i32> = Rc::new(RefCell::new(9));
        CxxVector::push_back_rvalue(
            (v8.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
            (__tmp_14.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        fn_1(v7.as_pointer(), {
            object!(__v, CxxVector<i32 , TestAllocator_int_ >, |__this| CopyConstructible::copy_constructor( __this, (v8 .as_pointer() ).bind::<LvalueRef<Const<CxxVector<i32 , TestAllocator_int_ >>>>() ));
            move_constructed(&__v.as_pointer())
        })
    });
    let src: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([1_u32, 2_u32, 3_u32])));
    let v9: Value<CxxVector<u32, CxxStdAllocator<u32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u32 , CxxStdAllocator<u32 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            src.decay(),
            src.decay().offset((3) as isize),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v9.as_pointer()).bind::<LvalueRef<Const<CxxVector<u32, CxxStdAllocator<u32>>>>>()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            (v9.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
            0_usize
        )
        .read())
            == 1_u32)
            && ((CxxVector::element(
                (v9.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
                1_usize
            )
            .read())
                == 2_u32))
            && ((CxxVector::element(
                (v9.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
                2_usize
            )
            .read())
                == 3_u32)
    );
    let v10: Value<CxxVector<u64, CxxStdAllocator<u64>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u64 , CxxStdAllocator<u64 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            src.decay(),
            src.decay().offset((3) as isize),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v10.as_pointer()).bind::<LvalueRef<Const<CxxVector<u64, CxxStdAllocator<u64>>>>>()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            (v10.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
            0_usize
        )
        .read())
            == 1_u64)
            && ((CxxVector::element(
                (v10.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
                1_usize
            )
            .read())
                == 2_u64))
            && ((CxxVector::element(
                (v10.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
                2_usize
            )
            .read())
                == 3_u64)
    );
    let v11: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            src.decay(),
            src.decay().offset((3) as isize),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v11.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            (v11.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 1)
            && ((CxxVector::element(
                (v11.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                1_usize
            )
            .read())
                == 2))
            && ((CxxVector::element(
                (v11.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                2_usize
            )
            .read())
                == 3)
    );
    let src1: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([1_u32, 2_u32, 3_u32])));
    let v12: Value<CxxVector<u32, CxxStdAllocator<u32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u32 , CxxStdAllocator<u32 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            src1.decay(),
            src1.decay().to_end(),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v12.as_pointer()).bind::<LvalueRef<Const<CxxVector<u32, CxxStdAllocator<u32>>>>>()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            (v12.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
            0_usize
        )
        .read())
            == 1_u32)
            && ((CxxVector::element(
                (v12.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
                1_usize
            )
            .read())
                == 2_u32))
            && ((CxxVector::element(
                (v12.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
                2_usize
            )
            .read())
                == 3_u32)
    );
    let buf: Value<Box<[u8]>> =
        Rc::new(RefCell::new(Box::new([10_u8, 20_u8, 30_u8, 40_u8, 50_u8])));
    let mut start: Ptr<u8> = buf.decay();
    let mut len: usize = 5_usize;
    let v13: Value<CxxVector<u8, CxxStdAllocator<u8>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u8 , CxxStdAllocator<u8 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            (start).clone(),
            start.offset((len) as isize),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v13.as_pointer()).bind::<LvalueRef<Const<CxxVector<u8, CxxStdAllocator<u8>>>>>()
        ) == 5_usize)
    );
    assert!(
        (((CxxVector::element(
            (v13.as_pointer()).bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
            0_usize
        )
        .read()) as i32)
            == 10)
            && (((CxxVector::element(
                (v13.as_pointer()).bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
                4_usize
            )
            .read()) as i32)
                == 50)
    );
    assert!(
        (((s1).wrapping_add(s2)).wrapping_add(
            ((CxxVector::at(
                (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, TestAllocator_int_>>>(),
                0_usize
            )
            .read()) as usize)
        ) == 103_usize)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
