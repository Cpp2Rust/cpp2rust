#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Complex {
    pub re: f64,
    pub img: f64,
}
pub unsafe fn Product_0(mut z1: Complex, mut z2: Complex) -> Complex {
    let mut ac: f64 = ((z1.re) * (z2.re));
    let mut bd: f64 = ((z1.img) * (z2.img));
    let mut ad: f64 = ((z1.re) * (z2.img));
    let mut bc: f64 = ((z1.img) * (z2.re));
    return Complex {
        re: ((ac) - (bd)),
        img: ((ad) + (bc)),
    };
}
pub unsafe fn Sum_1(mut z1: Complex, mut z2: Complex) -> Complex {
    let mut ac: f64 = ((z1.re) + (z2.re));
    let mut bd: f64 = ((z1.img) + (z2.img));
    return Complex { re: ac, img: bd };
}
pub unsafe fn Neg_2(mut z1: Complex) -> Complex {
    return Complex {
        re: -z1.re,
        img: -z1.img,
    };
}
pub unsafe fn fft_3(
    __return: *mut Option<Box<[Complex]>>,
    a: LvalueRef<Option<Box<[Complex]>>>,
    mut N: i32,
) {
    let a = (a.as_ptr() as *mut Option<Box<[Complex]>>);
    let mut y: Option<Box<[Complex]>> = Some(
        (0..(N as usize))
            .map(|_| <Complex>::default())
            .collect::<Box<[_]>>(),
    );
    let _dtor_y = std::mem::DropGuard::new(&raw mut y, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    if ((N) == (1)) {
        (*(((y)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
            .add((0_usize))
            .bind_lvalue())
        .as_ptr() as *mut Complex)) = Complex {
            re: (*(((*a)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                .add((0_usize))
                .bind_lvalue())
            .as_ptr() as *mut Complex))
                .re,
            img: (*(((*a)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                .add((0_usize))
                .bind_lvalue())
            .as_ptr() as *mut Complex))
                .img,
        };
        __return.write((y).take());
        return;
    }
    let mut w: Option<Box<[Complex]>> = Some(
        (0..(N as usize))
            .map(|_| <Complex>::default())
            .collect::<Box<[_]>>(),
    );
    let _dtor_w = std::mem::DropGuard::new(&raw mut w, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                let mut alpha: f64 =
                    ((((-2_i32 as f64) * (3.141592653589793_f64)) * (i as f64)) / (N as f64));
                (*(((w)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Complex)) = Complex {
                    re: (alpha).cos(),
                    img: (alpha).sin(),
                };
            }
            i.postfix_inc();
        }
    }
    let mut A0: Option<Box<[Complex]>> = Some(
        (0..(((N) / (2)) as usize))
            .map(|_| <Complex>::default())
            .collect::<Box<[_]>>(),
    );
    let _dtor_A0 = std::mem::DropGuard::new(&raw mut A0, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut A1: Option<Box<[Complex]>> = Some(
        (0..(((N) / (2)) as usize))
            .map(|_| <Complex>::default())
            .collect::<Box<[_]>>(),
    );
    let _dtor_A1 = std::mem::DropGuard::new(&raw mut A1, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((N) / (2))) {
            'for_body: {
                (*(((A0)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Complex)) = Complex {
                    re: (*(((*a)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                        .add((((i) * (2)) as usize))
                        .bind_lvalue())
                    .as_ptr() as *mut Complex))
                        .re,
                    img: (*(((*a)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                        .add((((i) * (2)) as usize))
                        .bind_lvalue())
                    .as_ptr() as *mut Complex))
                        .img,
                };
                (*(((A1)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Complex)) = Complex {
                    re: (*(((*a)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                        .add(((((i) * (2)) + (1)) as usize))
                        .bind_lvalue())
                    .as_ptr() as *mut Complex))
                        .re,
                    img: (*(((*a)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                        .add(((((i) * (2)) + (1)) as usize))
                        .bind_lvalue())
                    .as_ptr() as *mut Complex))
                        .img,
                };
            }
            i.postfix_inc();
        }
    }
    object!(y0, (Option<Box<[Complex]>>), |y0| fft_3(
        y0,
        LvalueRef::bind(&mut A0),
        ((N) / (2)),
    ));
    object!(y1, (Option<Box<[Complex]>>), |y1| fft_3(
        y1,
        LvalueRef::bind(&mut A1),
        ((N) / (2)),
    ));
    {
        let mut k: i32 = 0;
        'loop_: while ((k) < ((N) / (2))) {
            'for_body: {
                let mut yk: Complex = ({
                    let _z1: Complex = (*(((y0)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                        .add((k as usize))
                        .bind_lvalue())
                    .as_ptr() as *mut Complex));
                    let _z2: Complex = ({
                        let _z1: Complex = (*(((w)
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                            .add((k as usize))
                            .bind_lvalue())
                        .as_ptr() as *mut Complex));
                        let _z2: Complex = (*(((y1)
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                            .add((k as usize))
                            .bind_lvalue())
                        .as_ptr() as *mut Complex));
                        Product_0(_z1, _z2)
                    });
                    Sum_1(_z1, _z2)
                });
                (*(((y)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                    .add((k as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Complex)) = Complex {
                    re: yk.re,
                    img: yk.img,
                };
                let mut yk_n2: Complex = ({
                    let _z1: Complex = (*(((y0)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                        .add((k as usize))
                        .bind_lvalue())
                    .as_ptr() as *mut Complex));
                    let _z2: Complex = Neg_2(
                        ({
                            let _z1: Complex = (*(((w)
                                .as_deref()
                                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                                .add((k as usize))
                                .bind_lvalue())
                            .as_ptr()
                                as *mut Complex));
                            let _z2: Complex = (*(((y1)
                                .as_deref()
                                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                                .add((k as usize))
                                .bind_lvalue())
                            .as_ptr()
                                as *mut Complex));
                            Product_0(_z1, _z2)
                        }),
                    );
                    Sum_1(_z1, _z2)
                });
                (*(((y)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                    .add((((k) + ((N) / (2))) as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Complex)) = Complex {
                    re: yk_n2.re,
                    img: yk_n2.img,
                };
            }
            k.postfix_inc();
        }
    }
    __return.write((y).take());
    return;
}
pub unsafe fn magnitude_4() -> i64 {
    return (-9_i64).abs();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut N: i32 = 4;
    let mut a: Option<Box<[Complex]>> = Some(
        (0..(N as usize))
            .map(|_| <Complex>::default())
            .collect::<Box<[_]>>(),
    );
    let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                (*(((a)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Complex)) = Complex {
                    re: ((i as f64) + (1_f64)),
                    img: 0_f64,
                };
            }
            i.postfix_inc();
        }
    }
    object!(b, (Option<Box<[Complex]>>), |b| fft_3(
        b,
        LvalueRef::bind(&mut a),
        N,
    ));
    let mut reals: Option<Box<[i32]>> =
        Some((0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>());
    let _dtor_reals = std::mem::DropGuard::new(&raw mut reals, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut imgs: Option<Box<[i32]>> = Some((0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>());
    let _dtor_imgs = std::mem::DropGuard::new(&raw mut imgs, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                (*(((reals)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut i32)) = ((((*(((b)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Complex))
                    .re)
                    .round()) as i32);
                (*(((imgs)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut i32)) = ((((*(((b)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Complex)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Complex))
                    .img)
                    .round()) as i32);
            }
            i.prefix_inc();
        }
    }
    assert!(
        ((((((((((reals)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add((0_usize))
            .bind_lvalue()
            .read())
            == (10))
            && (((imgs)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((0_usize))
                .bind_lvalue()
                .read())
                == (0)))
            && (((reals)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((1_usize))
                .bind_lvalue()
                .read())
                == (-2_i32)))
            && (((imgs)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((1_usize))
                .bind_lvalue()
                .read())
                == (2)))
            && (((reals)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((2_usize))
                .bind_lvalue()
                .read())
                == (-2_i32)))
            && (((imgs)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((2_usize))
                .bind_lvalue()
                .read())
                == (0)))
            && (((reals)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((3_usize))
                .bind_lvalue()
                .read())
                == (-2_i32)))
            && (((imgs)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((3_usize))
                .bind_lvalue()
                .read())
                == (-2_i32)))
    );
    let mut l: i64 = -5000000000_i64;
    let mut ll: i64 = -6000000000_i64;
    assert!((((l).abs()) == (5000000000_i64)));
    assert!((((ll).abs()) == (6000000000_i64)));
    let mut small: i64 = (-7_i32 as i64);
    let mut small_ll: i64 = (-8_i32 as i64);
    let mut narrowed: i32 = (((small).abs()) as i32);
    let mut narrowed_ll: i32 = (((small_ll).abs()) as i32);
    assert!(((narrowed) == (7)));
    assert!(((narrowed_ll) == (8)));
    assert!(((magnitude_4()) == (9_i64)));
    return 0;
}
impl Constructor<()> for Complex {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
