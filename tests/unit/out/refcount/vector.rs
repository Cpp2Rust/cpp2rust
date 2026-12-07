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
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub x: i32,
}
pub fn copy_0(copy_vector: CxxVector<i32, CxxStdAllocator<i32>>) {
    let copy_vector: Value<CxxVector<i32, CxxStdAllocator<i32>>> =
        Rc::new(RefCell::new(copy_vector));
}
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct Foo {
    #[offset(0)]
    #[byte_size(24)]
    pub a: CxxVector<i32, CxxStdAllocator<i32>>,
    #[offset(24)]
    #[byte_size(24)]
    pub b: CxxVector<i32, CxxStdAllocator<i32>>,
}
impl Foo {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Foo {
    fn default() -> Self {
        {
            Foo {
                a: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
                b: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct Wrapped {
    #[offset(0)]
    pub v: i32,
}
impl Wrapped {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
}
pub fn exchange_1(
    x: Ptr<CxxVector<i32, CxxStdAllocator<i32>>>,
    y: Ptr<CxxVector<i32, CxxStdAllocator<i32>>>,
) {
    Swappable::swap(
        ((x).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ((y).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v1: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 0_usize)
    );
    assert!(CxxVector::empty(
        (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
    ));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_0.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    assert!(
        !(CxxVector::empty(
            (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ))
    );
    CxxVector::pop_back(
        (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    );
    assert!(CxxVector::empty(
        (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
    ));
    let mut s1: usize = CxxVector::size(
        (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
    );
    CxxVector::resize(
        (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        100_usize,
    );
    assert!(
        (CxxVector::size(
            (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 100_usize)
    );
    assert!(
        ((CxxVector::element(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            99_usize
        )
        .read())
            == 0)
    );
    CxxVector::element(
        (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        0_usize,
    )
    .write(40);
    CxxVector::element(
        (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        99_usize,
    )
    .write(50);
    assert!(
        ((CxxVector::element(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 40)
    );
    assert!(
        ((CxxVector::element(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            99_usize
        )
        .read())
            == 50)
    );
    let v2: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 0_usize)
    );
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_1.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_2.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_3.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 3_usize)
    );
    CxxVector::erase(
        (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        <RandomAccessIterator<i32>>::from(CxxVector::begin(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        )),
    );
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 2_usize)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 2)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize
        )
        .read())
            == 3)
    );
    ({
        let __tmp_4: Value<i32> = Rc::new(RefCell::new(100));
        CxxVector::insert_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            <RandomAccessIterator<i32>>::from(CxxVector::begin(
                (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            )),
            (__tmp_4.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        copy_0({
            object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| CopyConstructible::copy_constructor( __this, (v2 .as_pointer() ).bind::<LvalueRef<Const<CxxVector<i32 , CxxStdAllocator<i32 > >>>>() ));
            move_constructed(&__v.as_pointer())
        })
    });
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 3_usize)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 100)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize
        )
        .read())
            == 2)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            2_usize
        )
        .read())
            == 3)
    );
    let x: Value<i32> = Rc::new(RefCell::new(7));
    CxxVector::insert(
        (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        <RandomAccessIterator<i32>>::from(
            CxxVector::begin(
                (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            )
            .iter_add(1_isize),
        ),
        (x.as_pointer()).bind::<LvalueRef<Const<i32>>>(),
    );
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 4_usize)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 100)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize
        )
        .read())
            == 7)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            2_usize
        )
        .read())
            == 2)
    );
    ({
        let __tmp_5: Value<i32> = Rc::new(RefCell::new(9));
        CxxVector::insert_fill(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            <RandomAccessIterator<i32>>::from(CxxVector::end(
                (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            )),
            2_usize,
            (__tmp_5.as_pointer()).bind::<LvalueRef<Const<i32>>>(),
        )
    });
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 6_usize)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            4_usize
        )
        .read())
            == 9)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            5_usize
        )
        .read())
            == 9)
    );
    CxxVector::insert_list(
        (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        <RandomAccessIterator<i32>>::from(
            CxxVector::begin(
                (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            )
            .iter_add(2_isize),
        ),
        (Rc::new(RefCell::new(CxxInitializerList::new([11, 12, 13]))).as_pointer())
            .bind::<ParameterObject<CxxInitializerList<i32>>>(),
    );
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 9_usize)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize
        )
        .read())
            == 7)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            2_usize
        )
        .read())
            == 11)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            3_usize
        )
        .read())
            == 12)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            4_usize
        )
        .read())
            == 13)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            5_usize
        )
        .read())
            == 2)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            8_usize
        )
        .read())
            == 9)
    );
    let src: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 21 , 22 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::insert_iterators(
        (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        <RandomAccessIterator<i32>>::from(CxxVector::begin(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        )),
        CxxVector::begin(
            (src.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
        CxxVector::end(
            (src.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
    );
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 11_usize)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 21)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize
        )
        .read())
            == 22)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            2_usize
        )
        .read())
            == 100)
    );
    CxxVector::erase(
        (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        <RandomAccessIterator<i32>>::from(CxxVector::begin(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        )),
    );
    CxxVector::erase(
        (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        <RandomAccessIterator<i32>>::from(CxxVector::begin(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        )),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                CxxVector::erase(
                    (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                    <RandomAccessIterator<i32>>::from(
                        CxxVector::begin(
                            (v2.as_pointer())
                                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                        )
                        .iter_add(1_isize),
                    ),
                );
            }
            i.prefix_inc();
        }
    }
    CxxVector::pop_back(
        (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    );
    CxxVector::pop_back(
        (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    );
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 3_usize)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 100)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize
        )
        .read())
            == 2)
    );
    assert!(
        ((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            2_usize
        )
        .read())
            == 3)
    );
    let mut s2: usize = CxxVector::size(
        (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
    );
    let v3: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, (100_usize , (Rc::new(RefCell::new(1 )).as_pointer()).bind::<LvalueRef<Const<i32 >>>()) ));
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 100_usize)
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                assert!(
                    ((CxxVector::element(
                        (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                        (i as usize)
                    )
                    .read())
                        == 1)
                );
            }
            i.prefix_inc();
        }
    }
    let v4: Value<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>> = Rc::new(RefCell::new({
        object!(
            __v,
            CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>,
            |__this| Constructor::constructor(__this, (100_usize,))
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v4.as_pointer())
                .bind::<LvalueRef<Const<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>>()
        ) == 100_usize)
    );
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < CxxVector::size(
                (v4.as_pointer())
                    .bind::<LvalueRef<Const<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>>(),
            ))
        {
            'for_body: {
                assert!(
                    (CxxVector::element(
                        (v4.as_pointer())
                            .bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
                        (i as usize)
                    )
                    .read())
                    .is_null()
                );
            }
            i.prefix_inc();
        }
    }
    let v5: Value<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>> = Rc::new(RefCell::new({
        object!(
            __v,
            CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>,
            |__this| Constructor::constructor(__this, (100_usize,))
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v5.as_pointer())
                .bind::<LvalueRef<Const<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>>()
        ) == 100_usize)
    );
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < CxxVector::size(
                (v5.as_pointer())
                    .bind::<LvalueRef<Const<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>>(),
            ))
        {
            'for_body: {
                assert!(
                    (CxxVector::element(
                        (v5.as_pointer())
                            .bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
                        (i as usize)
                    )
                    .read())
                    .is_null()
                );
            }
            i.prefix_inc();
        }
    }
    let v6: Value<CxxVector<f64, CxxStdAllocator<f64>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<f64 , CxxStdAllocator<f64 > >, |__this| Constructor::constructor( __this, (s2 , (Rc::new(RefCell::new(2_f64 )).as_pointer()).bind::<LvalueRef<Const<f64 >>>()) ));
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v6.as_pointer()).bind::<LvalueRef<Const<CxxVector<f64, CxxStdAllocator<f64>>>>>()
        ) == s2)
    );
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < s2) {
            'for_body: {
                assert!(
                    ((CxxVector::element(
                        (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
                        (i as usize)
                    )
                    .read())
                        == 2_f64)
                );
            }
            i.prefix_inc();
        }
    }
    let v7: Value<
        CxxVector<(Value<Ptr<i32>>, Value<i32>), CxxStdAllocator<(Value<Ptr<i32>>, Value<i32>)>>,
    > = Rc::new(RefCell::new({
        object!(
            __v,
            CxxVector<
                (Value<Ptr<i32>>, Value<i32>),
                CxxStdAllocator<(Value<Ptr<i32>>, Value<i32>)>,
            >,
            |__this| Constructor::constructor(__this, (200_usize,))
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size((v7.as_pointer()).bind::<LvalueRef<
            Const<
                CxxVector<
                    (Value<Ptr<i32>>, Value<i32>),
                    CxxStdAllocator<(Value<Ptr<i32>>, Value<i32>)>,
                >,
            >,
        >>())
            == 200_usize)
    );
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < 200_u32) {
            'for_body: {
                assert!(
                    ({
                        ((*(*CxxVector::element(
                            (v7.as_pointer()).bind::<LvalueRef<
                                CxxVector<
                                    (Value<Ptr<i32>>, Value<i32>),
                                    CxxStdAllocator<(Value<Ptr<i32>>, Value<i32>)>,
                                >,
                            >>(),
                            (i as usize),
                        )
                        .upgrade()
                        .deref())
                        .0
                        .borrow())
                        .is_null())
                            && ((*(*CxxVector::element(
                                (v7.as_pointer()).bind::<LvalueRef<
                                    CxxVector<
                                        (Value<Ptr<i32>>, Value<i32>),
                                        CxxStdAllocator<(Value<Ptr<i32>>, Value<i32>)>,
                                    >,
                                >>(),
                                (i as usize),
                            )
                            .upgrade()
                            .deref())
                            .1
                            .borrow())
                                == 0)
                    })
                );
            }
            i.prefix_inc();
        }
    }
    let mut p1: Ptr<f64> = CxxVector::data(
        (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
    );
    assert!(((p1.read()) == 2_f64));
    let mut p2: Ptr<i32> = CxxVector::data(
        (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    );
    assert!(((p2.read()) == 1));
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 1)
    );
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize
        )
        .read())
            == 1)
    );
    p2.write((99_f64 as i32));
    assert!(((p2.read()) == 99));
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 99)
    );
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize
        )
        .read())
            == 1)
    );
    p2.prefix_inc();
    p2.write(98);
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 99)
    );
    assert!(
        ((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize
        )
        .read())
            == 98)
    );
    assert!(
        (CxxVector::capacity(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 100_usize)
    );
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 100_usize)
    );
    CxxVector::reserve(
        (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        200_usize,
    );
    assert!(
        (CxxVector::capacity(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 200_usize)
    );
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 100_usize)
    );
    CxxVector::reserve(
        (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        50_usize,
    );
    assert!(
        (CxxVector::capacity(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 200_usize)
    );
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 100_usize)
    );
    CxxVector::reserve(
        (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        200_usize,
    );
    assert!(
        (CxxVector::capacity(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 200_usize)
    );
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 100_usize)
    );
    CxxVector::reserve(
        (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        201_usize,
    );
    assert!(
        (CxxVector::capacity(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 201_usize)
    );
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 100_usize)
    );
    assert!(
        ((CxxVector::back(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
        )
        .read())
            == 3)
    );
    assert!(
        ((CxxVector::back(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
        )
        .read())
            == 1)
    );
    assert!(
        (CxxVector::back(
            (v4.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>()
        )
        .read())
        .is_null()
    );
    assert!(
        (CxxVector::back(
            (v5.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>()
        )
        .read())
        .is_null()
    );
    assert!(
        ((CxxVector::back(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>()
        )
        .read())
            == 2_f64)
    );
    let ref0: Ptr<f64> = CxxVector::back(
        (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
    );
    ref0.write(5_f64);
    assert!(
        ((CxxVector::back(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>()
        )
        .read())
            == 5_f64)
    );
    let mut x0: f64 = (CxxVector::back(
        (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
    )
    .read());
    assert!((x0 == 5_f64));
    x0 = 6_f64;
    assert!(
        ((CxxVector::back(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>()
        )
        .read())
            == 5_f64)
    );
    let mut idx: i32 = 0;
    assert!(
        ((CxxVector::at(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
            (idx as usize)
        )
        .read())
            == 2_f64)
    );
    assert!(
        ((CxxVector::at(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
            (s2).wrapping_sub(1_usize)
        )
        .read())
            == 5_f64)
    );
    let ref1: Ptr<f64> = CxxVector::at(
        (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
        (s2).wrapping_sub(1_usize),
    );
    {
        ref1.with_mut(|__v| *__v = *__v + 1.5_f64)
    };
    assert!(
        ((CxxVector::at(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
            (s2).wrapping_sub(1_usize)
        )
        .read())
            == 6.5_f64)
    );
    let mut x1: f64 = (CxxVector::at(
        (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
        (s2).wrapping_sub(1_usize),
    )
    .read());
    assert!((x1 == 6.5_f64));
    x1 -= 1.5_f64;
    assert!(
        ((CxxVector::at(
            (v6.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
            (s2).wrapping_sub(1_usize)
        )
        .read())
            == 6.5_f64)
    );
    assert!(
        (((s1).wrapping_add(s2)).wrapping_add(
            ((CxxVector::at(
                (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                0_usize
            )
            .read()) as usize)
        ) == 103_usize)
    );
    let a: Value<S> = Rc::new(RefCell::new(S { x: 1 }));
    let pa: Value<Ptr<S>> = Rc::new(RefCell::new((a.as_pointer())));
    let v8: Value<CxxVector<Ptr<Ptr<S>>, CxxStdAllocator<Ptr<Ptr<S>>>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Ptr<Ptr<S>>, CxxStdAllocator<Ptr<Ptr<S>>>>);
        move_constructed(&__v.as_pointer())
    }));
    ({
        let __tmp_6: Value<Ptr<Ptr<S>>> = Rc::new(RefCell::new((pa.as_pointer())));
        CxxVector::push_back_rvalue(
            (v8.as_pointer())
                .bind::<LvalueRef<CxxVector<Ptr<Ptr<S>>, CxxStdAllocator<Ptr<Ptr<S>>>>>>(),
            (__tmp_6.as_pointer()).bind::<RvalueRef<Ptr<Ptr<S>>>>(),
        )
    });
    assert!(
        (((CxxVector::element(
            (v8.as_pointer())
                .bind::<LvalueRef<CxxVector<Ptr<Ptr<S>>, CxxStdAllocator<Ptr<Ptr<S>>>>>>(),
            0_usize
        )
        .read())
        .read())
        .with(|__s| __s.x)
            == 1)
    );
    let ppa: Value<Ptr<Ptr<S>>> = Rc::new(RefCell::new((pa.as_pointer())));
    let v9: Value<CxxVector<Ptr<Ptr<Ptr<S>>>, CxxStdAllocator<Ptr<Ptr<Ptr<S>>>>>> =
        Rc::new(RefCell::new({
            object!(
                __v,
                CxxVector<Ptr<Ptr<Ptr<S>>>, CxxStdAllocator<Ptr<Ptr<Ptr<S>>>>>
            );
            move_constructed(&__v.as_pointer())
        }));
    ({
        let __tmp_7: Value<Ptr<Ptr<Ptr<S>>>> = Rc::new(RefCell::new((ppa.as_pointer())));
        CxxVector::push_back_rvalue(
            (v9.as_pointer())
                .bind::<LvalueRef<CxxVector<Ptr<Ptr<Ptr<S>>>, CxxStdAllocator<Ptr<Ptr<Ptr<S>>>>>>>(
                ),
            (__tmp_7.as_pointer()).bind::<RvalueRef<Ptr<Ptr<Ptr<S>>>>>(),
        )
    });
    field!(
        (((CxxVector::element(
            (v9.as_pointer())
                .bind::<LvalueRef<CxxVector<Ptr<Ptr<Ptr<S>>>, CxxStdAllocator<Ptr<Ptr<Ptr<S>>>>>>>(
                ),
            0_usize
        )
        .read())
        .read())
        .read()),
        x
    )
    .write(2);
    assert!(({ (*a.borrow()).x } == 2));
    let v10: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , 3 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let v11: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 4 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    Swappable::swap(
        (v10.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        (v11.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    );
    assert!(
        (((CxxVector::size(
            (v10.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 1_usize)
            && ((CxxVector::element(
                (v10.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                0_usize
            )
            .read())
                == 4))
            && (CxxVector::size(
                (v11.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ) == 3_usize))
            && ((CxxVector::element(
                (v11.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                2_usize
            )
            .read())
                == 3)
    );
    let foo: Value<Foo> = Rc::new(RefCell::new(<Foo>::default()));
    ({
        let __tmp_8: Value<i32> = Rc::new(RefCell::new(5));
        CxxVector::push_back_rvalue(
            (field_ptr!(foo.as_pointer(), a))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_8.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_9: Value<i32> = Rc::new(RefCell::new(6));
        CxxVector::push_back_rvalue(
            (field_ptr!(foo.as_pointer(), b))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_9.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_10: Value<i32> = Rc::new(RefCell::new(7));
        CxxVector::push_back_rvalue(
            (field_ptr!(foo.as_pointer(), b))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_10.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    Swappable::swap(
        (field_ptr!(foo.as_pointer(), a)).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        (field_ptr!(foo.as_pointer(), b)).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    );
    assert!(
        ((CxxVector::size(
            (field_ptr!(foo.as_pointer(), a))
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 2_usize)
            && ((CxxVector::element(
                (field_ptr!(foo.as_pointer(), a))
                    .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                1_usize
            )
            .read())
                == 7))
            && ((CxxVector::element(
                (field_ptr!(foo.as_pointer(), b))
                    .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                0_usize
            )
            .read())
                == 5)
    );
    ({ exchange_1(field_ptr!(foo.as_pointer(), a), v10.as_pointer()) });
    assert!(
        ((CxxVector::size(
            (field_ptr!(foo.as_pointer(), a))
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 1_usize)
            && ((CxxVector::element(
                (field_ptr!(foo.as_pointer(), a))
                    .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                0_usize
            )
            .read())
                == 4))
            && ((CxxVector::element(
                (v10.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                1_usize
            )
            .read())
                == 7)
    );
    let v12: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    let moved: Value<i32> = Rc::new(RefCell::new(5));
    CxxVector::push_back_rvalue(
        (v12.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        (moved.as_pointer()).bind::<RvalueRef<i32>>(),
    );
    assert!(
        ({
            ((CxxVector::element(
                (v12.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                0_usize,
            )
            .read())
                == 5)
                && ((*moved.borrow()) == 5)
        })
    );
    let v13: Value<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>);
        move_constructed(&__v.as_pointer())
    }));
    let moved_ptr: Value<Ptr<i32>> = Rc::new(RefCell::new((moved.as_pointer())));
    CxxVector::push_back_rvalue(
        (v13.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
        (moved_ptr.as_pointer()).bind::<RvalueRef<Ptr<i32>>>(),
    );
    assert!(
        ({
            ((CxxVector::element(
                (v13.as_pointer())
                    .bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
                0_usize,
            )
            .read())
                == (moved.as_pointer()))
                && ({ (*moved_ptr.borrow()).clone() } == { (moved.as_pointer()) })
        })
    );
    let v14: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , 3 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let __rhs = ((CxxVector::at(
        (v14.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        1_usize,
    )
    .read())
        + (CxxVector::back(
            (v14.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        )
        .read()));
    CxxVector::at(
        (v14.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        0_usize,
    )
    .write(__rhs);
    {
        CxxVector::front(
            (v14.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        )
        .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ((CxxVector::element(
            (v14.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 6)
            && ((CxxVector::at(
                (v14.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                2_usize
            )
            .read())
                == 3)
    );
    let v15: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , 3 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let front: Ptr<i32> = CxxVector::front(
        (v15.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    );
    {
        front.with_mut(|__v| *__v = *__v + 1)
    };
    let mut vp: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> = (v15.as_pointer());
    let __rhs = (CxxVector::at(
        ((vp).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        0_usize,
    )
    .read());
    CxxVector::back(((vp).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>())
        .write(__rhs);
    let mut last: Ptr<i32> =
        (CxxVector::back(((vp).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()));
    {
        last.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ((CxxVector::element(
            (v15.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 2)
            && ((CxxVector::element(
                (v15.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                2_usize
            )
            .read())
                == 3)
    );
    let v16: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , 3 , 4 , 5 , 6 , 7 , 8 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let after_v16: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 0 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let inserted: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
        ({
            let __tmp_11: Value<i32> = Rc::new(RefCell::new(7));
            CxxVector::insert_rvalue(
                (v16.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                <RandomAccessIterator<i32>>::from(
                    CxxVector::begin(
                        (v16.as_pointer())
                            .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                    )
                    .iter_add(1_isize),
                ),
                (__tmp_11.as_pointer()).bind::<RvalueRef<i32>>(),
            )
        }),
    ));
    {
        ({ (*inserted.borrow()).iter_deref() }).with_mut(|__v| *__v = *__v + 1)
    };
    let nine: Value<i32> = Rc::new(RefCell::new(9));
    let inserted_copy: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::insert(
        (v16.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        <RandomAccessIterator<i32>>::from(CxxVector::begin(
            (v16.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        )),
        (nine.as_pointer()).bind::<LvalueRef<Const<i32>>>(),
    )));
    {
        ({ (*inserted_copy.borrow()).iter_deref() }).with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        (((CxxVector::element(
            (v16.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 10)
            && ((CxxVector::element(
                (v16.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                2_usize
            )
            .read())
                == 8))
            && ((CxxVector::element(
                (after_v16.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                0_usize
            )
            .read())
                == 0)
    );
    {
        let ints: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
        let longs: Value<CxxVector<i64, CxxStdAllocator<i64>>> = Rc::new(RefCell::new({
            object!(__v, CxxVector<i64 , CxxStdAllocator<i64 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 10_i64 , 20_i64 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i64 >>>(),) ));
            move_constructed(&__v.as_pointer())
        }));
        let pos: Value<RandomAccessIterator<i64>> =
            Rc::new(RefCell::new(CxxVector::insert_iterators(
                (longs.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
                <RandomAccessIterator<i64>>::from(
                    CxxVector::begin(
                        (longs.as_pointer())
                            .bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
                    )
                    .iter_add(1_isize),
                ),
                ints.decay(),
                ints.decay().offset((3) as isize),
            )));
        assert!(
            (((CxxVector::size(
                (longs.as_pointer())
                    .bind::<LvalueRef<Const<CxxVector<i64, CxxStdAllocator<i64>>>>>()
            ) == 5_usize)
                && ((({ (*pos.borrow()).iter_deref() }).read()) == 1_i64))
                && ((CxxVector::element(
                    (longs.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
                    3_usize
                )
                .read())
                    == 3_i64))
                && ((CxxVector::element(
                    (longs.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
                    4_usize
                )
                .read())
                    == 20_i64)
        );
        let more: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
            object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 4 , 5 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
            move_constructed(&__v.as_pointer())
        }));
        CxxVector::insert_iterators(
            (longs.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
            <RandomAccessIterator<i64>>::from(CxxVector::end(
                (longs.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
            )),
            CxxVector::begin(
                (more.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
            CxxVector::end(
                (more.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
        );
        assert!(
            (CxxVector::size(
                (longs.as_pointer())
                    .bind::<LvalueRef<Const<CxxVector<i64, CxxStdAllocator<i64>>>>>()
            ) == 7_usize)
                && ((CxxVector::element(
                    (longs.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
                    6_usize
                )
                .read())
                    == 5_i64)
        );
        let doubles: Value<CxxVector<f64, CxxStdAllocator<f64>>> = Rc::new(RefCell::new({
            object!(__v, CxxVector<f64 , CxxStdAllocator<f64 > >);
            move_constructed(&__v.as_pointer())
        }));
        CxxVector::insert_iterators(
            (doubles.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
            <RandomAccessIterator<f64>>::from(CxxVector::begin(
                (doubles.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
            )),
            ints.decay(),
            ints.decay().offset((2) as isize),
        );
        assert!(
            (CxxVector::size(
                (doubles.as_pointer())
                    .bind::<LvalueRef<Const<CxxVector<f64, CxxStdAllocator<f64>>>>>()
            ) == 2_usize)
                && ((CxxVector::element(
                    (doubles.as_pointer())
                        .bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
                    1_usize
                )
                .read())
                    == 2_f64)
        );
        let wrapped: Value<CxxVector<Wrapped, CxxStdAllocator<Wrapped>>> = Rc::new(RefCell::new({
            object!(__v, CxxVector<Wrapped , CxxStdAllocator<Wrapped > >);
            move_constructed(&__v.as_pointer())
        }));
        CxxVector::insert_iterators(
            (wrapped.as_pointer())
                .bind::<LvalueRef<CxxVector<Wrapped, CxxStdAllocator<Wrapped>>>>(),
            <RandomAccessIterator<Wrapped>>::from(CxxVector::begin(
                (wrapped.as_pointer())
                    .bind::<LvalueRef<CxxVector<Wrapped, CxxStdAllocator<Wrapped>>>>(),
            )),
            ints.decay(),
            ints.decay().offset((3) as isize),
        );
        assert!(
            (CxxVector::size(
                (wrapped.as_pointer())
                    .bind::<LvalueRef<Const<CxxVector<Wrapped, CxxStdAllocator<Wrapped>>>>>()
            ) == 3_usize)
                && (CxxVector::element(
                    (wrapped.as_pointer())
                        .bind::<LvalueRef<CxxVector<Wrapped, CxxStdAllocator<Wrapped>>>>(),
                    2_usize
                )
                .with(|__s| __s.v)
                    == 3)
        );
        let same: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
            object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 7 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
            move_constructed(&__v.as_pointer())
        }));
        CxxVector::insert_iterators(
            (same.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            <RandomAccessIterator<i32>>::from(CxxVector::begin(
                (same.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            )),
            CxxVector::begin(
                (more.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
            CxxVector::end(
                (more.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
        );
        assert!(
            ((CxxVector::size(
                (same.as_pointer())
                    .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ) == 3_usize)
                && ((CxxVector::element(
                    (same.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                    0_usize
                )
                .read())
                    == 4))
                && ((CxxVector::element(
                    (same.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                    2_usize
                )
                .read())
                    == 7)
        );
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
