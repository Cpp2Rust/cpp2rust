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
    if c {
        (a.as_pointer())
    } else {
        (b.as_pointer())
    }
    .with_mut(|__v| {
        __v.prefix_inc();
    });
    return (((*a.borrow()) * 10) + (*b.borrow()));
}
pub fn lehmer_3(mut sigma: Ptr<u32>, mut len: u32, mut code: Ptr<u32>) {
    object!(items, CxxVector<u32>, |items| Constructor::constructor(
        (items.clone()),
        ((len as usize),)
    ));
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < len) {
            'for_body: {
                CxxVector::element((items.as_pointer()).bind_lvalue(), (i as usize)).write(i);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < len) {
            'for_body: {
                object!(it, RandomAccessIterator<u32>, |it| {
                    let __tmp_0: Value<RandomAccessIterator<u32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let __tmp_1: Value<RandomAccessIterator<u32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        let __it = ({
                            (__tmp_0.as_pointer())
                                .write(CxxVector::begin((items.as_pointer()).bind_lvalue()));
                            __tmp_0.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            (__tmp_1.as_pointer())
                                .write(CxxVector::end((items.as_pointer()).bind_lvalue()));
                            __tmp_1.as_pointer()
                        })
                        .bind_parameter_object();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            sigma.offset((i) as isize).clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (it.clone()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    }
                });
                {
                    let __tmp_3: Value<RandomAccessIterator<u32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    assert!(match ({
                        (__tmp_3.as_pointer())
                            .write(CxxVector::end((items.as_pointer()).bind_lvalue()));
                        __tmp_3.as_pointer()
                    },)
                    {
                        (__tmp_2,) => {
                            NotEqualComparable::is_not_equal(
                                (it.as_pointer()).bind_lvalue_const(),
                                ((__tmp_2).clone()).bind_lvalue_const(),
                            )
                        }
                    })
                };
                {
                    let __tmp_5: Value<RandomAccessIterator<u32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let __rhs = ((match ({
                        (__tmp_5.as_pointer())
                            .write(CxxVector::begin((items.as_pointer()).bind_lvalue()));
                        __tmp_5.as_pointer()
                    },)
                    {
                        (__tmp_4,) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                (it.as_pointer()).bind_lvalue_const(),
                                ((__tmp_4).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as u32);
                    elem!(code, i).write(__rhs)
                };
                {
                    let __tmp_6: Value<RandomAccessIterator<u32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        let __v: Value<RandomAccessIterator<u32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::erase(
                            (items.as_pointer()).bind_lvalue(),
                            ({
                                CopyConstructible::copy_constructor(
                                    (__tmp_6.as_pointer()),
                                    (it.as_pointer()).bind_lvalue_const(),
                                );
                                __tmp_6.as_pointer()
                            })
                            .bind_parameter_object(),
                        ));
                    }
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn sum_4(v: Ptr<CxxVector<i32>>) -> i32 {
    let mut s: i32 = 0;
    {
        object!(it, RandomAccessIterator<i32>, |it| (it.clone())
            .write(CxxVector::begin(((v).clone()).bind_lvalue())));
        'loop_: while {
            let __tmp_8: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            match ({
                (__tmp_8.as_pointer()).write(CxxVector::end(((v).clone()).bind_lvalue()));
                __tmp_8.as_pointer()
            },)
            {
                (__tmp_7,) => NotEqualComparable::is_not_equal(
                    (it.as_pointer()).bind_lvalue_const(),
                    ((__tmp_7).clone()).bind_lvalue_const(),
                ),
            }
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
    object!(v, CxxVector<i32>, |v| {
        let __tmp_9: Value<CxxInitializerList<i32>>;
        Constructor::constructor(
            (v.clone()),
            (({
                __tmp_9 = Rc::new(RefCell::new(CxxInitializerList::new([1, 2, 3])));
                __tmp_9.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    assert!((({ sum_4(v.as_pointer(),) }) == 6));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
