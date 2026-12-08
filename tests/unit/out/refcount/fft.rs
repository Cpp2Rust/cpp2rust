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
#[byte_size(16)]
pub struct Complex {
    #[offset(0)]
    pub re: f64,
    #[offset(8)]
    pub img: f64,
}
pub fn Product_0(mut z1: Complex, mut z2: Complex) -> Complex {
    let mut ac: f64 = (z1.re * z2.re);
    let mut bd: f64 = (z1.img * z2.img);
    let mut ad: f64 = (z1.re * z2.img);
    let mut bc: f64 = (z1.img * z2.re);
    return Complex {
        re: (ac - bd),
        img: (ad + bc),
    };
}
pub fn Sum_1(mut z1: Complex, mut z2: Complex) -> Complex {
    let mut ac: f64 = (z1.re + z2.re);
    let mut bd: f64 = (z1.img + z2.img);
    return Complex { re: ac, img: bd };
}
pub fn Neg_2(mut z1: Complex) -> Complex {
    return Complex {
        re: -z1.re,
        img: -z1.img,
    };
}
pub fn fft_3(
    __return: Ptr<Option<Value<Box<[Complex]>>>>,
    a: Ptr<Option<Value<Box<[Complex]>>>>,
    mut N: i32,
) {
    let mut y: Option<Value<Box<[Complex]>>> = Some(Rc::new(RefCell::new(
        (0..(N as usize))
            .map(|_| <Complex>::default())
            .collect::<Box<[_]>>(),
    )));
    if (N == 1) {
        y.decay().offset(0_usize).write(Complex {
            re: ({ (*a.upgrade().deref()).decay().offset(0_usize) }).with(|__s| __s.re),
            img: ({ (*a.upgrade().deref()).decay().offset(0_usize) }).with(|__s| __s.img),
        });
        __return.write(y.take());
        return;
    }
    let mut w: Option<Value<Box<[Complex]>>> = Some(Rc::new(RefCell::new(
        (0..(N as usize))
            .map(|_| <Complex>::default())
            .collect::<Box<[_]>>(),
    )));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                let mut alpha: f64 = ((((-2_i32 as f64) * 3.141592653589793_f64)
                    * ((*i.borrow()) as f64))
                    / (N as f64));
                let __rhs = Complex {
                    re: alpha.cos(),
                    img: alpha.sin(),
                };
                w.decay()
                    .offset(({ ((*i.borrow()) as usize) }))
                    .write(__rhs);
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let A0: Value<Option<Value<Box<[Complex]>>>> =
        Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
            (0..((N / 2) as usize))
                .map(|_| <Complex>::default())
                .collect::<Box<[_]>>(),
        )))));
    let A1: Value<Option<Value<Box<[Complex]>>>> =
        Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
            (0..((N / 2) as usize))
                .map(|_| <Complex>::default())
                .collect::<Box<[_]>>(),
        )))));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < (N / 2)) {
            'for_body: {
                ({
                    (*A0.borrow())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                })
                .write(Complex {
                    re: ({
                        (*a.upgrade().deref())
                            .decay()
                            .offset(({ (((*i.borrow()) * 2) as usize) }))
                    })
                    .with(|__s| __s.re),
                    img: ({
                        (*a.upgrade().deref())
                            .decay()
                            .offset(({ (((*i.borrow()) * 2) as usize) }))
                    })
                    .with(|__s| __s.img),
                });
                ({
                    (*A1.borrow())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                })
                .write(Complex {
                    re: ({
                        (*a.upgrade().deref())
                            .decay()
                            .offset(({ ((((*i.borrow()) * 2) + 1) as usize) }))
                    })
                    .with(|__s| __s.re),
                    img: ({
                        (*a.upgrade().deref())
                            .decay()
                            .offset(({ ((((*i.borrow()) * 2) + 1) as usize) }))
                    })
                    .with(|__s| __s.img),
                });
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    object!(y0, Option<Value<Box<[Complex]>>>, |y0| ({
        fft_3(y0.clone(), A0.as_pointer(), (N / 2))
    }));
    object!(y1, Option<Value<Box<[Complex]>>>, |y1| ({
        fft_3(y1.clone(), A1.as_pointer(), (N / 2))
    }));
    {
        let k: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*k.borrow()) < (N / 2)) {
            'for_body: {
                let mut yk: Complex = ({
                    Sum_1(
                        {
                            (*({
                                (*y0.borrow())
                                    .decay()
                                    .offset(({ ((*k.borrow()) as usize) }))
                            })
                            .upgrade()
                            .deref())
                        },
                        ({
                            Product_0(
                                {
                                    (*w.decay()
                                        .offset(({ ((*k.borrow()) as usize) }))
                                        .upgrade()
                                        .deref())
                                },
                                {
                                    (*({
                                        (*y1.borrow())
                                            .decay()
                                            .offset(({ ((*k.borrow()) as usize) }))
                                    })
                                    .upgrade()
                                    .deref())
                                },
                            )
                        }),
                    )
                });
                y.decay()
                    .offset(({ ((*k.borrow()) as usize) }))
                    .write(Complex {
                        re: yk.re,
                        img: yk.img,
                    });
                let mut yk_n2: Complex = ({
                    Sum_1(
                        {
                            (*({
                                (*y0.borrow())
                                    .decay()
                                    .offset(({ ((*k.borrow()) as usize) }))
                            })
                            .upgrade()
                            .deref())
                        },
                        ({
                            Neg_2(
                                ({
                                    Product_0(
                                        {
                                            (*w.decay()
                                                .offset(({ ((*k.borrow()) as usize) }))
                                                .upgrade()
                                                .deref())
                                        },
                                        {
                                            (*({
                                                (*y1.borrow())
                                                    .decay()
                                                    .offset(({ ((*k.borrow()) as usize) }))
                                            })
                                            .upgrade()
                                            .deref())
                                        },
                                    )
                                }),
                            )
                        }),
                    )
                });
                y.decay()
                    .offset(({ (((*k.borrow()) + (N / 2)) as usize) }))
                    .write(Complex {
                        re: yk_n2.re,
                        img: yk_n2.img,
                    });
            }
            PrefixIncrement::prefix_increment((k.as_pointer()).bind_lvalue());
        }
    }
    __return.write(y.take());
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut N: i32 = 4;
    let a: Value<Option<Value<Box<[Complex]>>>> =
        Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
            (0..(N as usize))
                .map(|_| <Complex>::default())
                .collect::<Box<[_]>>(),
        )))));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                ({ (*a.borrow()).decay().offset(({ ((*i.borrow()) as usize) })) }).write({
                    Complex {
                        re: (((*i.borrow()) as f64) + 1_f64),
                        img: 0_f64,
                    }
                });
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    object!(b, Option<Value<Box<[Complex]>>>, |b| ({
        fft_3(b.clone(), a.as_pointer(), N)
    }));
    let mut reals: Option<Value<Box<[i32]>>> = Some(Rc::new(RefCell::new(
        (0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
    )));
    let mut imgs: Option<Value<Box<[i32]>>> = Some(Rc::new(RefCell::new(
        (0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
    )));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                reals.decay().offset(({ ((*i.borrow()) as usize) })).write(
                    ((({ (*b.borrow()).decay().offset(({ ((*i.borrow()) as usize) })) })
                        .with(|__s| __s.re)
                        .round()) as i32),
                );
                imgs.decay().offset(({ ((*i.borrow()) as usize) })).write(
                    ((({ (*b.borrow()).decay().offset(({ ((*i.borrow()) as usize) })) })
                        .with(|__s| __s.img)
                        .round()) as i32),
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    assert!(
        ((((((((reals.decay().offset(0_usize).read()) == 10)
            && ((imgs.decay().offset(0_usize).read()) == 0))
            && ((reals.decay().offset(1_usize).read()) == -2_i32))
            && ((imgs.decay().offset(1_usize).read()) == 2))
            && ((reals.decay().offset(2_usize).read()) == -2_i32))
            && ((imgs.decay().offset(2_usize).read()) == 0))
            && ((reals.decay().offset(3_usize).read()) == -2_i32))
            && ((imgs.decay().offset(3_usize).read()) == -2_i32)
    );
    let mut l: i64 = -5000000000_i64;
    let mut ll: i64 = -6000000000_i64;
    assert!((l.abs() == 5000000000_i64));
    assert!((ll.abs() == 6000000000_i64));
    let mut small: i64 = (-7_i32 as i64);
    let mut small_ll: i64 = (-8_i32 as i64);
    let mut narrowed: i32 = ((small.abs()) as i32);
    let mut narrowed_ll: i32 = ((small_ll.abs()) as i32);
    assert!((narrowed == 7));
    assert!((narrowed_ll == 8));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
