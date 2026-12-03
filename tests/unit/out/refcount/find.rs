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
)]
#[byte_size(4)]
pub struct P {
    #[offset(0)]
    pub x: i32,
}
impl WeaklyEqualityComparableWith for P {
    fn equal(this: Ptr<Self>, o: Ptr<P>) -> bool {
        return ({ this.with(|__s| __s.x) } == { o.with(|__s| __s.x) });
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
            let __tmp_4: Value<i32> = Rc::new(RefCell::new(2));
            {
                let mut __tmp_3 = { (*v_end.borrow()).clone() };
                let mut __it = ({ (*v_begin.borrow()).clone() });
                while __it != __tmp_3
                    && !WeaklyEqualityComparableWith::equal(
                        __it.iter_deref(),
                        __tmp_4.as_pointer().clone(),
                    )
                {
                    __it.iter_inc();
                }
                __it
            }
        }),
    ));
    let mut v_result_true: bool = (*it.borrow()) != v.decay().end();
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
    let mut m_result_true: bool = (*m_begin.borrow()) != (*m_end.borrow());
    assert!(
        ((v_result_true) && (m_result_true))
            && (({
                let __tmp_10: Value<i32> = Rc::new(RefCell::new(2));
                {
                    let mut __tmp_8 = { v.decay().begin() };
                    let mut __tmp_9 = { v.decay().begin() };
                    let mut __it = (__tmp_8).clone();
                    while __it != __tmp_9
                        && !WeaklyEqualityComparableWith::equal(
                            __it.iter_deref(),
                            __tmp_10.as_pointer().clone(),
                        )
                    {
                        __it.iter_inc();
                    }
                    __it
                }
            }) == v.decay().begin())
    );
    let w: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([1, 2, 3, 4, 5])));
    assert!(
        ({
            let __tmp_13: Value<i32> = Rc::new(RefCell::new(4));
            {
                let mut __tmp_11 = { w.decay().begin().iter_add(2_isize) };
                let mut __tmp_12 = { w.decay().end() };
                let mut __it = (__tmp_11).clone();
                while __it != __tmp_12
                    && !WeaklyEqualityComparableWith::equal(
                        __it.iter_deref(),
                        __tmp_13.as_pointer().clone(),
                    )
                {
                    __it.iter_inc();
                }
                __it
            }
        }) == w.decay().begin().iter_add(3_isize)
    );
    assert!(
        ({
            let __tmp_16: Value<i32> = Rc::new(RefCell::new(1));
            {
                let mut __tmp_14 = { w.decay().begin().iter_add(2_isize) };
                let mut __tmp_15 = { w.decay().end() };
                let mut __it = (__tmp_14).clone();
                while __it != __tmp_15
                    && !WeaklyEqualityComparableWith::equal(
                        __it.iter_deref(),
                        __tmp_16.as_pointer().clone(),
                    )
                {
                    __it.iter_inc();
                }
                __it
            }
        }) == w.decay().end()
    );
    assert!(
        ({
            let __tmp_19: Value<i32> = Rc::new(RefCell::new(5));
            {
                let mut __tmp_17 = { w.decay().begin().iter_add(2_isize) };
                let mut __tmp_18 = { w.decay().begin().iter_add(4_isize) };
                let mut __it = (__tmp_17).clone();
                while __it != __tmp_18
                    && !WeaklyEqualityComparableWith::equal(
                        __it.iter_deref(),
                        __tmp_19.as_pointer().clone(),
                    )
                {
                    __it.iter_inc();
                }
                __it
            }
        }) == w.decay().begin().iter_add(4_isize)
    );
    let p: Value<Vec<P>> = Rc::new(RefCell::new(Vec::from([
        P { x: 0 },
        P { x: 1 },
        P { x: 2 },
    ])));
    assert!(
        ({
            let __tmp_22: Value<P> = Rc::new(RefCell::new(P { x: 1 }));
            {
                let mut __tmp_20 = { p.decay().begin() };
                let mut __tmp_21 = { p.decay().end() };
                let mut __it = (__tmp_20).clone();
                while __it != __tmp_21
                    && !WeaklyEqualityComparableWith::equal(
                        __it.iter_deref(),
                        (__tmp_22.as_pointer()).clone(),
                    )
                {
                    __it.iter_inc();
                }
                __it
            }
        }) == p.decay().begin().iter_add(1_isize)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
