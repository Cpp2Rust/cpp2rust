extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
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
impl Cpp17EqualityComparable for P {
    type EqualResult = bool;
    fn equal(__lhs: LvalueRef<Const<P>>, __rhs: LvalueRef<Const<P>>) -> Self::EqualResult {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ P::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_0.as_pointer())
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(2));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_1.as_pointer())
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(3));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_2.as_pointer())
    });
    let v_begin: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(v.decay().begin()));
    let v_end: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(v.decay().end()));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
        ({
            let __tmp_3: Value<i32> = Rc::new(RefCell::new(2));
            {
                let __it: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(({ (*v_begin.borrow()).clone() })));
                let __last: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(({ (*v_end.borrow()).clone() })));
                while ConvertibleTo::<bool>::convert_value(
                    <RandomAccessIterator<i32> as WeaklyEqualityComparableWith>::not_equal(
                        LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__it.as_pointer()),
                        LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__last.as_pointer()),
                    ),
                ) && !ConvertibleTo::<bool>::convert_value(<i32 as Cpp17EqualityComparable<
                    i32,
                >>::equal(
                    LvalueRef::<Const<i32>>::bind(__it.borrow().iter_deref()),
                    LvalueRef::<Const<i32>>::bind(__tmp_3.as_pointer().clone()),
                )) {
                    __it.borrow_mut().iter_inc();
                }
                __it.borrow().clone()
            }
        }),
    ));
    let mut v_result_true: bool = match (Rc::new(RefCell::new(v.decay().end())).as_pointer(),) {
        (__tmp_4,) => {
            ConvertibleTo::<bool>::convert_value(WeaklyEqualityComparableWith::not_equal(
                LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(it.as_pointer()),
                LvalueRef::<Const<RandomAccessIterator<i32>>>::bind((__tmp_4).clone()),
            ))
        }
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
    let mut m_result_true: bool =
        ConvertibleTo::<bool>::convert_value(WeaklyEqualityComparableWith::not_equal(
            LvalueRef::<Const<BidirectionalIterator<(Value<i32>, Value<f64>)>>>::bind(
                m_begin.as_pointer(),
            ),
            LvalueRef::<Const<BidirectionalIterator<(Value<i32>, Value<f64>)>>>::bind(
                m_end.as_pointer(),
            ),
        ));
    assert!(( ( v_result_true ) && ( m_result_true ) ) && ( match (Rc::new(RefCell::new(({ let __tmp_9 : Value<i32 > = Rc::new(RefCell::new(2 )); {let __it: Value<RandomAccessIterator<i32 > > = Rc::new(RefCell::new(v .decay() .begin() )); let __last: Value<RandomAccessIterator<i32 > > = Rc::new(RefCell::new(v .decay() .begin() )); while ConvertibleTo::<bool>::convert_value(<RandomAccessIterator<i32 >  as WeaklyEqualityComparableWith>::not_equal( LvalueRef::<Const<RandomAccessIterator<i32 > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<i32 > >>::bind(__last.as_pointer()), )) && !ConvertibleTo::<bool>::convert_value(<i32  as Cpp17EqualityComparable<i32 >>::equal( LvalueRef::<Const<i32 >>::bind(__it.borrow().iter_deref()), LvalueRef::<Const<i32 >>::bind(__tmp_9.as_pointer().clone()), )) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) )).as_pointer(), Rc::new(RefCell::new(v .decay() .begin() )).as_pointer(),) { (__tmp_8, __tmp_10,) => { ConvertibleTo::<bool>::convert_value(Cpp17EqualityComparable::equal( LvalueRef::<Const<RandomAccessIterator<i32 > >>::bind((__tmp_8 ).clone()), LvalueRef::<Const<RandomAccessIterator<i32 > >>::bind((__tmp_10 ).clone()), )) } } ) );
    let w: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([1, 2, 3, 4, 5])));
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_12: Value<i32> = Rc::new(RefCell::new(4));
                {
                    let __it: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(w.decay().begin().iter_add(2_isize)));
                    let __last: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(w.decay().end()));
                    while ConvertibleTo::<bool>::convert_value(
                        <RandomAccessIterator<i32> as WeaklyEqualityComparableWith>::not_equal(
                            LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__it.as_pointer()),
                            LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(
                                __last.as_pointer(),
                            ),
                        ),
                    ) && !ConvertibleTo::<bool>::convert_value(
                        <i32 as Cpp17EqualityComparable<i32>>::equal(
                            LvalueRef::<Const<i32>>::bind(__it.borrow().iter_deref()),
                            LvalueRef::<Const<i32>>::bind(__tmp_12.as_pointer().clone()),
                        ),
                    ) {
                        __it.borrow_mut().iter_inc();
                    }
                    __it.borrow().clone()
                }
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(w.decay().begin().iter_add(3_isize))).as_pointer(),
    ) {
        (__tmp_11, __tmp_13) => {
            ConvertibleTo::<bool>::convert_value(Cpp17EqualityComparable::equal(
                LvalueRef::<Const<RandomAccessIterator<i32>>>::bind((__tmp_11).clone()),
                LvalueRef::<Const<RandomAccessIterator<i32>>>::bind((__tmp_13).clone()),
            ))
        }
    });
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_15: Value<i32> = Rc::new(RefCell::new(1));
                {
                    let __it: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(w.decay().begin().iter_add(2_isize)));
                    let __last: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(w.decay().end()));
                    while ConvertibleTo::<bool>::convert_value(
                        <RandomAccessIterator<i32> as WeaklyEqualityComparableWith>::not_equal(
                            LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__it.as_pointer()),
                            LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(
                                __last.as_pointer(),
                            ),
                        ),
                    ) && !ConvertibleTo::<bool>::convert_value(
                        <i32 as Cpp17EqualityComparable<i32>>::equal(
                            LvalueRef::<Const<i32>>::bind(__it.borrow().iter_deref()),
                            LvalueRef::<Const<i32>>::bind(__tmp_15.as_pointer().clone()),
                        ),
                    ) {
                        __it.borrow_mut().iter_inc();
                    }
                    __it.borrow().clone()
                }
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(w.decay().end())).as_pointer(),
    ) {
        (__tmp_14, __tmp_16) => {
            ConvertibleTo::<bool>::convert_value(Cpp17EqualityComparable::equal(
                LvalueRef::<Const<RandomAccessIterator<i32>>>::bind((__tmp_14).clone()),
                LvalueRef::<Const<RandomAccessIterator<i32>>>::bind((__tmp_16).clone()),
            ))
        }
    });
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_18: Value<i32> = Rc::new(RefCell::new(5));
                {
                    let __it: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(w.decay().begin().iter_add(2_isize)));
                    let __last: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(w.decay().begin().iter_add(4_isize)));
                    while ConvertibleTo::<bool>::convert_value(
                        <RandomAccessIterator<i32> as WeaklyEqualityComparableWith>::not_equal(
                            LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__it.as_pointer()),
                            LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(
                                __last.as_pointer(),
                            ),
                        ),
                    ) && !ConvertibleTo::<bool>::convert_value(
                        <i32 as Cpp17EqualityComparable<i32>>::equal(
                            LvalueRef::<Const<i32>>::bind(__it.borrow().iter_deref()),
                            LvalueRef::<Const<i32>>::bind(__tmp_18.as_pointer().clone()),
                        ),
                    ) {
                        __it.borrow_mut().iter_inc();
                    }
                    __it.borrow().clone()
                }
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(w.decay().begin().iter_add(4_isize))).as_pointer(),
    ) {
        (__tmp_17, __tmp_19) => {
            ConvertibleTo::<bool>::convert_value(Cpp17EqualityComparable::equal(
                LvalueRef::<Const<RandomAccessIterator<i32>>>::bind((__tmp_17).clone()),
                LvalueRef::<Const<RandomAccessIterator<i32>>>::bind((__tmp_19).clone()),
            ))
        }
    });
    let p: Value<Vec<P>> = Rc::new(RefCell::new(Vec::from([
        P { x: 0 },
        P { x: 1 },
        P { x: 2 },
    ])));
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_21: Value<P> = Rc::new(RefCell::new(P { x: 1 }));
                {
                    let __it: Value<RandomAccessIterator<P>> =
                        Rc::new(RefCell::new(p.decay().begin()));
                    let __last: Value<RandomAccessIterator<P>> =
                        Rc::new(RefCell::new(p.decay().end()));
                    while ConvertibleTo::<bool>::convert_value(
                        <RandomAccessIterator<P> as WeaklyEqualityComparableWith>::not_equal(
                            LvalueRef::<Const<RandomAccessIterator<P>>>::bind(__it.as_pointer()),
                            LvalueRef::<Const<RandomAccessIterator<P>>>::bind(__last.as_pointer()),
                        ),
                    ) && !ConvertibleTo::<bool>::convert_value(
                        <P as Cpp17EqualityComparable<P>>::equal(
                            LvalueRef::<Const<P>>::bind(__it.borrow().iter_deref()),
                            LvalueRef::<Const<P>>::bind((__tmp_21.as_pointer()).clone()),
                        ),
                    ) {
                        __it.borrow_mut().iter_inc();
                    }
                    __it.borrow().clone()
                }
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(p.decay().begin().iter_add(1_isize))).as_pointer(),
    ) {
        (__tmp_20, __tmp_22) => {
            ConvertibleTo::<bool>::convert_value(Cpp17EqualityComparable::equal(
                LvalueRef::<Const<RandomAccessIterator<P>>>::bind((__tmp_20).clone()),
                LvalueRef::<Const<RandomAccessIterator<P>>>::bind((__tmp_22).clone()),
            ))
        }
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
