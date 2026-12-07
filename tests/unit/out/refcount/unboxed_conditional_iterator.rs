extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn median_0(mut w: i32, mut n: i32, mut nw: i32) -> i32 {
    let mut mx: i32 = if (w > n) { w } else { n };
    let mut mn: i32 = ((w + n) - mx);
    if (nw > mx) {
        return mn;
    } else if (nw < mn) {
        return mx;
    }
    return ((n + w) - nw);
}
pub fn at_least_1(mut w: i32, mut lo: i32) -> i32 {
    let mut bound: i32 = lo;
    return if (w > bound) { w } else { bound };
}
pub fn assign_2(mut c: bool, mut v: i32) -> i32 {
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    if c {
        (a.as_pointer())
    } else {
        (b.as_pointer())
    }
    .write(v);
    PrefixIncrement::prefix_increment(
        (if c {
            (a.as_pointer())
        } else {
            (b.as_pointer())
        })
        .bind_lvalue(),
    );
    return (((*a.borrow()) * 10) + (*b.borrow()));
}
pub fn lehmer_3(mut sigma: Ptr<u32>, mut len: u32, mut code: Ptr<u32>) {
    let items: Value<CxxVector<u32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<u32, CxxStdAllocator<u32>>, |__this| {
            Constructor::constructor(__this, ((len as usize),))
        });
        move_constructed(&__v.as_pointer())
    }));
    {
        let i: Value<u32> = Rc::new(RefCell::new(0_u32));
        'loop_: while ((*i.borrow()) < len) {
            'for_body: {
                let __rhs = (*i.borrow());
                CxxVector::element(
                    (items.as_pointer()).bind_lvalue(),
                    ({ ((*i.borrow()) as usize) }),
                )
                .write(__rhs);
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    {
        let i: Value<u32> = Rc::new(RefCell::new(0_u32));
        'loop_: while ((*i.borrow()) < len) {
            'for_body: {
                let it: Value<RandomAccessIterator<u32>> = Rc::new(RefCell::new({
                    let __it: Value<RandomAccessIterator<u32>> = Rc::new(RefCell::new(
                        CxxVector::begin((items.as_pointer()).bind_lvalue()),
                    ));
                    let __last: Value<RandomAccessIterator<u32>> = Rc::new(RefCell::new(
                        CxxVector::end((items.as_pointer()).bind_lvalue()),
                    ));
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                            .as_pointer()
                            .bind_lvalue_const(),
                        ({ sigma.offset((*i.borrow()) as isize) })
                            .clone()
                            .bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    __it.borrow().clone()
                }));
                assert!(match (Rc::new(RefCell::new(CxxVector::end(
                    (items.as_pointer()).bind_lvalue()
                )))
                .as_pointer(),)
                {
                    (__tmp_0,) => {
                        NotEqualComparable::is_not_equal(
                            (it.as_pointer()).bind_lvalue_const(),
                            ((__tmp_0).clone()).bind_lvalue_const(),
                        )
                    }
                });
                let __rhs = ((match (Rc::new(RefCell::new(CxxVector::begin(
                    (items.as_pointer()).bind_lvalue(),
                )))
                .as_pointer(),)
                {
                    (__tmp_1,) => {
                        object!(__r, isize, |__this| Subtraction::subtraction(
                            __this,
                            (it.as_pointer()).bind_lvalue_const(),
                            ((__tmp_1).clone()).bind_lvalue_const()
                        ));
                        move_constructed(&__r.as_pointer())
                    }
                }) as u32);
                {
                    let __place = elem!(code, (*i.borrow()));
                    __place.write(__rhs)
                };
                CxxVector::erase(
                    (items.as_pointer()).bind_lvalue(),
                    <RandomAccessIterator<u32>>::from(({ (*it.borrow()).clone() })),
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
}
pub fn sum_4(v: Ptr<CxxVector<i32>>) -> i32 {
    let mut s: i32 = 0;
    {
        let it: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(CxxVector::begin(((v).clone()).bind_lvalue())));
        'loop_: while match (
            Rc::new(RefCell::new(CxxVector::end(((v).clone()).bind_lvalue()))).as_pointer(),
        ) {
            (__tmp_2,) => NotEqualComparable::is_not_equal(
                (it.as_pointer()).bind_lvalue_const(),
                ((__tmp_2).clone()).bind_lvalue_const(),
            ),
        } {
            'for_body: {
                s += (Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                    .as_pointer()
                    .read());
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ median_0(1, 5, 7,) }) == 1));
    assert!((({ median_0(1, 5, 0,) }) == 5));
    assert!((({ median_0(1, 5, 3,) }) == 3));
    assert!((({ at_least_1(1, 3,) }) == 3));
    assert!((({ at_least_1(4, 3,) }) == 4));
    assert!((({ assign_2(true, 5,) }) == 62));
    assert!((({ assign_2(false, 5,) }) == 16));
    let sigma: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([2_u32, 0_u32, 3_u32, 1_u32])));
    let code: Value<Box<[u32]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_u32).collect::<Box<[u32]>>()));
    ({ lehmer_3(sigma.decay(), 4_u32, code.decay()) });
    assert!(
        ({
            ((((*code.borrow())[(0) as usize] == 2_u32)
                && ((*code.borrow())[(1) as usize] == 0_u32))
                && ((*code.borrow())[(2) as usize] == 1_u32))
                && ((*code.borrow())[(3) as usize] == 0_u32)
        })
    );
    let v: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    (Rc::new(RefCell::new(CxxInitializerList::new([1, 2, 3]))).as_pointer())
                        .bind_parameter_object(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
    assert!((({ sum_4(v.as_pointer(),) }) == 6));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
