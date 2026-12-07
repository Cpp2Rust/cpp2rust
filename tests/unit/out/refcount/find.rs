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
pub struct P {
    #[offset(0)]
    pub x: i32,
}
impl P {
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<P>) -> bool {
        return ({ this.with(|__s| __s.x) } == { o.with(|__s| __s.x) });
    }
}
comparisons!(
    P,
    is_equal = |__lhs, __rhs| { ({ P::operator_eq((__lhs).clone(), (__rhs).clone(),) }) },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_0.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_1.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_2.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    let v_begin: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    )));
    let v_end: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::end(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    )));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
        ({
            let __tmp_3: Value<i32> = Rc::new(RefCell::new(2));
            {
                let __it: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(({ (*v_begin.borrow()).clone() })));
                let __last: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(({ (*v_end.borrow()).clone() })));
                while <RandomAccessIterator<i32> as NotEqualComparable>::is_not_equal(
                    __it.as_pointer().bind(),
                    __last.as_pointer().bind(),
                ) && !<i32 as Cpp17EqualityComparable<i32>>::is_equal(
                    __it.borrow().iter_deref().bind(),
                    __tmp_3.as_pointer().clone().bind(),
                ) {
                    __it.borrow_mut().iter_inc();
                }
                __it.borrow().clone()
            }
        }),
    ));
    let mut v_result_true: bool = match (Rc::new(RefCell::new(CxxVector::end(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    )))
    .as_pointer(),)
    {
        (__tmp_4,) => NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
            ((__tmp_4).clone()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
        ),
    };
    let m: Value<Map<i32, (Value<i32>, Value<f64>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(1)).as_pointer(),) {
        (__tmp_5,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_5, |__k| cpp_move!(__k), || 0_f64) })
        }
    }
    .write(1_f64);
    match (Rc::new(RefCell::new(2)).as_pointer(),) {
        (__tmp_6,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_6, |__k| cpp_move!(__k), || 0_f64) })
        }
    }
    .write(2_f64);
    match (Rc::new(RefCell::new(3)).as_pointer(),) {
        (__tmp_7,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_7, |__k| cpp_move!(__k), || 0_f64) })
        }
    }
    .write(3_f64);
    let m_begin: Value<BidirectionalIterator<(Value<i32>, Value<f64>)>> = Rc::new(RefCell::new(
        m.as_pointer()
            .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.begin()),
    ));
    let m_end: Value<BidirectionalIterator<(Value<i32>, Value<f64>)>> = Rc::new(RefCell::new(
        m.as_pointer()
            .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.end()),
    ));
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (m_begin.as_pointer())
            .bind::<LvalueRef<Const<BidirectionalIterator<(Value<i32>, Value<f64>)>>>>(),
        (m_end.as_pointer())
            .bind::<LvalueRef<Const<BidirectionalIterator<(Value<i32>, Value<f64>)>>>>(),
    );
    assert!(
        ((v_result_true) && (m_result_true))
            && (match (
                Rc::new(RefCell::new(
                    ({
                        let __tmp_9: Value<i32> = Rc::new(RefCell::new(2));
                        {
                            let __it: Value<RandomAccessIterator<i32>> =
                                Rc::new(RefCell::new(CxxVector::begin(
                                    (v.as_pointer())
                                        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                                )));
                            let __last: Value<RandomAccessIterator<i32>> =
                                Rc::new(RefCell::new(CxxVector::begin(
                                    (v.as_pointer())
                                        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                                )));
                            while <RandomAccessIterator<i32> as NotEqualComparable>::is_not_equal(
                                __it.as_pointer().bind(),
                                __last.as_pointer().bind(),
                            ) && !<i32 as Cpp17EqualityComparable<i32>>::is_equal(
                                __it.borrow().iter_deref().bind(),
                                __tmp_9.as_pointer().clone().bind(),
                            ) {
                                __it.borrow_mut().iter_inc();
                            }
                            __it.borrow().clone()
                        }
                    })
                ))
                .as_pointer(),
                Rc::new(RefCell::new(CxxVector::begin(
                    (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
                )))
                .as_pointer(),
            ) {
                (__tmp_8, __tmp_10) => {
                    Cpp17EqualityComparable::is_equal(
                        ((__tmp_8).clone()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
                        ((__tmp_10).clone()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
                    )
                }
            })
    );
    let w: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , 3 , 4 , 5 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_12: Value<i32> = Rc::new(RefCell::new(4));
                {
                    let __it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
                        CxxVector::begin(
                            (w.as_pointer())
                                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                        )
                        .iter_add(2_isize),
                    ));
                    let __last: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(CxxVector::end(
                            (w.as_pointer())
                                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                        )));
                    while <RandomAccessIterator<i32> as NotEqualComparable>::is_not_equal(
                        __it.as_pointer().bind(),
                        __last.as_pointer().bind(),
                    ) && !<i32 as Cpp17EqualityComparable<i32>>::is_equal(
                        __it.borrow().iter_deref().bind(),
                        __tmp_12.as_pointer().clone().bind(),
                    ) {
                        __it.borrow_mut().iter_inc();
                    }
                    __it.borrow().clone()
                }
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(
            CxxVector::begin(
                (w.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
            )
            .iter_add(3_isize)
        ))
        .as_pointer(),
    ) {
        (__tmp_11, __tmp_13) => {
            Cpp17EqualityComparable::is_equal(
                ((__tmp_11).clone()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
                ((__tmp_13).clone()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
            )
        }
    });
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_15: Value<i32> = Rc::new(RefCell::new(1));
                {
                    let __it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
                        CxxVector::begin(
                            (w.as_pointer())
                                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                        )
                        .iter_add(2_isize),
                    ));
                    let __last: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(CxxVector::end(
                            (w.as_pointer())
                                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                        )));
                    while <RandomAccessIterator<i32> as NotEqualComparable>::is_not_equal(
                        __it.as_pointer().bind(),
                        __last.as_pointer().bind(),
                    ) && !<i32 as Cpp17EqualityComparable<i32>>::is_equal(
                        __it.borrow().iter_deref().bind(),
                        __tmp_15.as_pointer().clone().bind(),
                    ) {
                        __it.borrow_mut().iter_inc();
                    }
                    __it.borrow().clone()
                }
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(CxxVector::end(
            (w.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
        )))
        .as_pointer(),
    ) {
        (__tmp_14, __tmp_16) => {
            Cpp17EqualityComparable::is_equal(
                ((__tmp_14).clone()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
                ((__tmp_16).clone()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
            )
        }
    });
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_18: Value<i32> = Rc::new(RefCell::new(5));
                {
                    let __it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
                        CxxVector::begin(
                            (w.as_pointer())
                                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                        )
                        .iter_add(2_isize),
                    ));
                    let __last: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
                        CxxVector::begin(
                            (w.as_pointer())
                                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                        )
                        .iter_add(4_isize),
                    ));
                    while <RandomAccessIterator<i32> as NotEqualComparable>::is_not_equal(
                        __it.as_pointer().bind(),
                        __last.as_pointer().bind(),
                    ) && !<i32 as Cpp17EqualityComparable<i32>>::is_equal(
                        __it.borrow().iter_deref().bind(),
                        __tmp_18.as_pointer().clone().bind(),
                    ) {
                        __it.borrow_mut().iter_inc();
                    }
                    __it.borrow().clone()
                }
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(
            CxxVector::begin(
                (w.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
            )
            .iter_add(4_isize)
        ))
        .as_pointer(),
    ) {
        (__tmp_17, __tmp_19) => {
            Cpp17EqualityComparable::is_equal(
                ((__tmp_17).clone()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
                ((__tmp_19).clone()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
            )
        }
    });
    let p: Value<CxxVector<P, CxxStdAllocator<P>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<P , CxxStdAllocator<P > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ P { x : 0 , } , P { x : 1 , } , P { x : 2 , } , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<P >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_21: Value<P> = Rc::new(RefCell::new(P { x: 1 }));
                {
                    let __it: Value<RandomAccessIterator<P>> =
                        Rc::new(RefCell::new(CxxVector::begin(
                            (p.as_pointer()).bind::<LvalueRef<CxxVector<P, CxxStdAllocator<P>>>>(),
                        )));
                    let __last: Value<RandomAccessIterator<P>> =
                        Rc::new(RefCell::new(CxxVector::end(
                            (p.as_pointer()).bind::<LvalueRef<CxxVector<P, CxxStdAllocator<P>>>>(),
                        )));
                    while <RandomAccessIterator<P> as NotEqualComparable>::is_not_equal(
                        __it.as_pointer().bind(),
                        __last.as_pointer().bind(),
                    ) && !<P as Cpp17EqualityComparable<P>>::is_equal(
                        __it.borrow().iter_deref().bind(),
                        (__tmp_21.as_pointer()).clone().bind(),
                    ) {
                        __it.borrow_mut().iter_inc();
                    }
                    __it.borrow().clone()
                }
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(
            CxxVector::begin(
                (p.as_pointer()).bind::<LvalueRef<CxxVector<P, CxxStdAllocator<P>>>>()
            )
            .iter_add(1_isize)
        ))
        .as_pointer(),
    ) {
        (__tmp_20, __tmp_22) => {
            Cpp17EqualityComparable::is_equal(
                ((__tmp_20).clone()).bind::<LvalueRef<Const<RandomAccessIterator<P>>>>(),
                ((__tmp_22).clone()).bind::<LvalueRef<Const<RandomAccessIterator<P>>>>(),
            )
        }
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
