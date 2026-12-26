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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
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
    a: LvalueRef<Option<Value<Box<[Complex]>>>>,
    mut N: i32,
) {
    let a = a.as_pointer();
    let y: Value<Option<Value<Box<[Complex]>>>> =
        Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
            (0..(N as usize))
                .map(|_| <Complex>::default())
                .collect::<Box<[_]>>(),
        )))));
    let _dtor_y = DestroyGuard::new(&y);
    if (N == 1) {
        (y.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
            .offset((0_usize))
            .write(Complex {
                re: ((a).clone())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                    .offset((0_usize))
                    .with(|__s| __s.re),
                img: ((a).clone())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                    .offset((0_usize))
                    .with(|__s| __s.img),
            });
        __return.write((*y.borrow_mut()).take());
        return;
    }
    let w: Value<Option<Value<Box<[Complex]>>>> =
        Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
            (0..(N as usize))
                .map(|_| <Complex>::default())
                .collect::<Box<[_]>>(),
        )))));
    let _dtor_w = DestroyGuard::new(&w);
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                let mut alpha: f64 =
                    ((((-2_i32 as f64) * 3.141592653589793_f64) * (i as f64)) / (N as f64));
                let __rhs = Complex {
                    re: (alpha).cos(),
                    img: (alpha).sin(),
                };
                (w.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                    .offset((i as usize))
                    .write(__rhs);
            }
            i.postfix_inc();
        }
    }
    let A0: Value<Option<Value<Box<[Complex]>>>> =
        Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
            (0..((N / 2) as usize))
                .map(|_| <Complex>::default())
                .collect::<Box<[_]>>(),
        )))));
    let _dtor_A0 = DestroyGuard::new(&A0);
    let A1: Value<Option<Value<Box<[Complex]>>>> =
        Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
            (0..((N / 2) as usize))
                .map(|_| <Complex>::default())
                .collect::<Box<[_]>>(),
        )))));
    let _dtor_A1 = DestroyGuard::new(&A1);
    {
        let mut i: i32 = 0;
        'loop_: while (i < (N / 2)) {
            'for_body: {
                (A0.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                    .offset((i as usize))
                    .write(Complex {
                        re: ((a).clone())
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                            .offset(((i * 2) as usize))
                            .with(|__s| __s.re),
                        img: ((a).clone())
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                            .offset(((i * 2) as usize))
                            .with(|__s| __s.img),
                    });
                (A1.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                    .offset((i as usize))
                    .write(Complex {
                        re: ((a).clone())
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                            .offset((((i * 2) + 1) as usize))
                            .with(|__s| __s.re),
                        img: ((a).clone())
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                            .offset((((i * 2) + 1) as usize))
                            .with(|__s| __s.img),
                    });
            }
            i.postfix_inc();
        }
    }
    object!(y0, (Option<Value<Box<[Complex]>>>), |y0| ({
        fft_3(y0.clone(), LvalueRef::bind(A0.as_pointer()), (N / 2))
    }));
    object!(y1, (Option<Value<Box<[Complex]>>>), |y1| ({
        fft_3(y1.clone(), LvalueRef::bind(A1.as_pointer()), (N / 2))
    }));
    {
        let mut k: i32 = 0;
        'loop_: while (k < (N / 2)) {
            'for_body: {
                let mut yk: Complex = ({
                    Sum_1(
                        {
                            (*(y0.as_pointer())
                                .bind_lvalue_const()
                                .as_pointer()
                                .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                                .offset((k as usize))
                                .upgrade()
                                .deref())
                        },
                        ({
                            Product_0(
                                {
                                    (*(w.as_pointer())
                                        .bind_lvalue_const()
                                        .as_pointer()
                                        .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                                        .offset((k as usize))
                                        .upgrade()
                                        .deref())
                                },
                                {
                                    (*(y1.as_pointer())
                                        .bind_lvalue_const()
                                        .as_pointer()
                                        .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                                        .offset((k as usize))
                                        .upgrade()
                                        .deref())
                                },
                            )
                        }),
                    )
                });
                (y.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                    .offset((k as usize))
                    .write(Complex {
                        re: yk.re,
                        img: yk.img,
                    });
                let mut yk_n2: Complex = ({
                    Sum_1(
                        {
                            (*(y0.as_pointer())
                                .bind_lvalue_const()
                                .as_pointer()
                                .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                                .offset((k as usize))
                                .upgrade()
                                .deref())
                        },
                        ({
                            Neg_2(
                                ({
                                    Product_0(
                                        {
                                            (*(w.as_pointer())
                                                .bind_lvalue_const()
                                                .as_pointer()
                                                .with(|__p: &Option<Value<Box<[Complex]>>>| {
                                                    __p.decay()
                                                })
                                                .offset((k as usize))
                                                .upgrade()
                                                .deref())
                                        },
                                        {
                                            (*(y1.as_pointer())
                                                .bind_lvalue_const()
                                                .as_pointer()
                                                .with(|__p: &Option<Value<Box<[Complex]>>>| {
                                                    __p.decay()
                                                })
                                                .offset((k as usize))
                                                .upgrade()
                                                .deref())
                                        },
                                    )
                                }),
                            )
                        }),
                    )
                });
                (y.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                    .offset(((k + (N / 2)) as usize))
                    .write(Complex {
                        re: yk_n2.re,
                        img: yk_n2.img,
                    });
            }
            k.postfix_inc();
        }
    }
    __return.write((*y.borrow_mut()).take());
    return;
}
pub fn magnitude_4() -> i64 {
    return (-9_i64).abs();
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
    let _dtor_a = DestroyGuard::new(&a);
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                (a.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                    .offset((i as usize))
                    .write(Complex {
                        re: ((i as f64) + 1_f64),
                        img: 0_f64,
                    });
            }
            i.postfix_inc();
        }
    }
    object!(b, (Option<Value<Box<[Complex]>>>), |b| ({
        fft_3(b.clone(), LvalueRef::bind(a.as_pointer()), N)
    }));
    let reals: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(Some(Rc::new(
        RefCell::new((0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>()),
    ))));
    let _dtor_reals = DestroyGuard::new(&reals);
    let imgs: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(Some(Rc::new(
        RefCell::new((0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>()),
    ))));
    let _dtor_imgs = DestroyGuard::new(&imgs);
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                (reals.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                    .offset((i as usize))
                    .write(
                        ((((b.as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                            .offset((i as usize))
                            .with(|__s| __s.re))
                        .round()) as i32),
                    );
                (imgs.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                    .offset((i as usize))
                    .write(
                        ((((b.as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Box<[Complex]>>>| __p.decay())
                            .offset((i as usize))
                            .with(|__s| __s.img))
                        .round()) as i32),
                    );
            }
            i.prefix_inc();
        }
    }
    assert!(
        ((((((((((reals.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
            .offset((0_usize))
            .read())
            == 10)
            && (((imgs.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                .offset((0_usize))
                .read())
                == 0))
            && (((reals.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                .offset((1_usize))
                .read())
                == -2_i32))
            && (((imgs.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                .offset((1_usize))
                .read())
                == 2))
            && (((reals.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                .offset((2_usize))
                .read())
                == -2_i32))
            && (((imgs.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                .offset((2_usize))
                .read())
                == 0))
            && (((reals.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                .offset((3_usize))
                .read())
                == -2_i32))
            && (((imgs.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                .offset((3_usize))
                .read())
                == -2_i32))
    );
    let mut l: i64 = -5000000000_i64;
    let mut ll: i64 = -6000000000_i64;
    assert!(((l).abs() == 5000000000_i64));
    assert!(((ll).abs() == 6000000000_i64));
    let mut small: i64 = (-7_i32 as i64);
    let mut small_ll: i64 = (-8_i32 as i64);
    let mut narrowed: i32 = (((small).abs()) as i32);
    let mut narrowed_ll: i32 = (((small_ll).abs()) as i32);
    assert!((narrowed == 7));
    assert!((narrowed_ll == 8));
    assert!((({ magnitude_4() }) == 9_i64));
    return 0;
}
impl Constructor<()> for Complex {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}
