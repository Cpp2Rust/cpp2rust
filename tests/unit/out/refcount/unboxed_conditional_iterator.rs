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
    let items: Value<Vec<u32>> = Rc::new(RefCell::new(Vec::from_fn((len as usize), |_| 0_u32)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < len) {
            'for_body: {
                (*items.borrow_mut())[(i as usize)] = i;
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < len) {
            'for_body: {
                let it: Value<RandomAccessIterator<u32>> = Rc::new(RefCell::new({
                    let __it: Value<RandomAccessIterator<u32>> =
                        Rc::new(RefCell::new(items.decay().begin()));
                    let __last: Value<RandomAccessIterator<u32>> =
                        Rc::new(RefCell::new(items.decay().end()));
                    while ConvertibleTo::<bool>::convert_value(
                        <RandomAccessIterator<u32> as WeaklyEqualityComparableWith>::not_equal(
                            LvalueRef::<Const<RandomAccessIterator<u32>>>::bind(__it.as_pointer()),
                            LvalueRef::<Const<RandomAccessIterator<u32>>>::bind(
                                __last.as_pointer(),
                            ),
                        ),
                    ) && !ConvertibleTo::<bool>::convert_value(
                        <u32 as WeaklyEqualityComparableWith<u32>>::equal(
                            LvalueRef::<Const<u32>>::bind(__it.borrow().iter_deref()),
                            LvalueRef::<Const<u32>>::bind(sigma.offset((i) as isize).clone()),
                        ),
                    ) {
                        __it.borrow_mut().iter_inc();
                    }
                    __it.borrow().clone()
                }));
                assert!(
                    match (Rc::new(RefCell::new(items.decay().end())).as_pointer(),) {
                        (__tmp_0,) => {
                            ConvertibleTo::<bool>::convert_value(
                                WeaklyEqualityComparableWith::not_equal(
                                    LvalueRef::<Const<RandomAccessIterator<u32>>>::bind(
                                        it.as_pointer(),
                                    ),
                                    LvalueRef::<Const<RandomAccessIterator<u32>>>::bind(
                                        (__tmp_0).clone(),
                                    ),
                                ),
                            )
                        }
                    }
                );
                let __rhs = (((*it.borrow()).iter_distance(&items.decay().begin())) as u32);
                elem!(code, i).write(__rhs);
                {
                    let mut __tmp_1 =
                        { <RandomAccessIterator<u32>>::from(({ (*it.borrow()).clone() })) };
                    items
                        .as_pointer()
                        .with_mut(|__v: &mut Vec<u32>| __v.remove(__tmp_1.index()));
                    (__tmp_1).clone()
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn sum_4(v: Ptr<Vec<i32>>) -> i32 {
    let mut s: i32 = 0;
    {
        let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(v.decay().begin()));
        'loop_: while match (Rc::new(RefCell::new(v.decay().end())).as_pointer(),) {
            (__tmp_2,) => {
                ConvertibleTo::<bool>::convert_value(WeaklyEqualityComparableWith::not_equal(
                    LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(it.as_pointer()),
                    LvalueRef::<Const<RandomAccessIterator<i32>>>::bind((__tmp_2).clone()),
                ))
            }
        } {
            'for_body: {
                s += (({ (*it.borrow()).iter_deref() }).read());
            }
            {
                (*it.borrow_mut()).iter_inc();
            };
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
    let v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([1, 2, 3])));
    assert!((({ sum_4(v.as_pointer(),) }) == 6));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
