#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn matalloc_0(
    __return: *mut Option<Box<[Option<Box<[i32]>>]>>,
    mut n: i32,
    mut p: i32,
    mut e: i32,
) {
    let mut m: Option<Box<[Option<Box<[i32]>>]>> =
        Some((0..(n as usize)).map(|_| None).collect::<Box<[_]>>());
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                {
                    temporary!(__tmp_2: Option<Box<[i32]>> = ZeroInitialization::zero_init());
                    match (
                        ((((m)
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |s| {
                                s.as_ptr() as *mut Option<Box<[i32]>>
                            })
                            .add((i as usize))
                            .bind_lvalue())
                        .as_ptr() as *mut Option<Box<[i32]>>)
                            as *mut Option<Box<[i32]>>),
                        (temporary!(
                            __tmp_2 = Some((0..(p as usize)).map(|_| 0_i32).collect::<Box<[_]>>(),)
                        ) as *mut Option<Box<[i32]>>),
                    ) {
                        (__tmp_0, __tmp_1) => {
                            (*__tmp_0) = (*__tmp_1).take();
                            (&raw mut (*__tmp_0)).bind_lvalue()
                        }
                    }
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (p)) {
                        'for_body: {
                            (*(((*(((m)
                                .as_deref()
                                .map_or(::std::ptr::null_mut(), |s| {
                                    s.as_ptr() as *mut Option<Box<[i32]>>
                                })
                                .add((i as usize))
                                .bind_lvalue())
                            .as_ptr()
                                as *mut Option<Box<[i32]>>))
                                .as_deref()
                                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                                .add((j as usize))
                                .bind_lvalue())
                            .as_ptr() as *mut i32)) = e;
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    __return.write((m).take());
    return;
}
pub unsafe fn matmul_1(
    __return: *mut Option<Box<[Option<Box<[i32]>>]>>,
    m1: ParameterObject<Option<Box<[Option<Box<[i32]>>]>>>,
    mut n1: i32,
    mut p1: i32,
    m2: ParameterObject<Option<Box<[Option<Box<[i32]>>]>>>,
    mut n2: i32,
    mut p2: i32,
) {
    let m1 = (m1.as_ptr() as *mut Option<Box<[Option<Box<[i32]>>]>>);
    let m2 = (m2.as_ptr() as *mut Option<Box<[Option<Box<[i32]>>]>>);
    object!(m3, (Option<Box<[Option<Box<[i32]>>]>>), |m3| matalloc_0(
        m3, n1, p2, 0,
    ));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n1)) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    let mut sum: i32 = 0;
                    'loop_: while ((j) < (p2)) {
                        'for_body: {
                            {
                                let mut k: i32 = 0;
                                'loop_: while ((k) < (p1)) {
                                    'for_body: {
                                        sum += ((*(((*(((*m1)
                                            .as_deref()
                                            .map_or(::std::ptr::null_mut(), |s| {
                                                s.as_ptr() as *mut Option<Box<[i32]>>
                                            })
                                            .add((i as usize))
                                            .bind_lvalue())
                                        .as_ptr()
                                            as *mut Option<Box<[i32]>>))
                                            .as_deref()
                                            .map_or(::std::ptr::null_mut(), |s| {
                                                s.as_ptr() as *mut i32
                                            })
                                            .add((k as usize))
                                            .bind_lvalue())
                                        .as_ptr()
                                            as *mut i32))
                                            * (*(((*(((*m2)
                                                .as_deref()
                                                .map_or(::std::ptr::null_mut(), |s| {
                                                    s.as_ptr() as *mut Option<Box<[i32]>>
                                                })
                                                .add((k as usize))
                                                .bind_lvalue())
                                            .as_ptr()
                                                as *mut Option<Box<[i32]>>))
                                                .as_deref()
                                                .map_or(::std::ptr::null_mut(), |s| {
                                                    s.as_ptr() as *mut i32
                                                })
                                                .add((j as usize))
                                                .bind_lvalue())
                                            .as_ptr()
                                                as *mut i32)));
                                    }
                                    k.prefix_inc();
                                }
                            }
                            (*(((*(((m3)
                                .as_deref()
                                .map_or(::std::ptr::null_mut(), |s| {
                                    s.as_ptr() as *mut Option<Box<[i32]>>
                                })
                                .add((i as usize))
                                .bind_lvalue())
                            .as_ptr()
                                as *mut Option<Box<[i32]>>))
                                .as_deref()
                                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                                .add((j as usize))
                                .bind_lvalue())
                            .as_ptr() as *mut i32)) = sum;
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    __return.write((m3).take());
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: i32 = 1;
    let mut p: i32 = 10;
    object!(m1, (Option<Box<[Option<Box<[i32]>>]>>), |m1| matalloc_0(
        m1, n, p, 1,
    ));
    object!(m2, (Option<Box<[Option<Box<[i32]>>]>>), |m2| matalloc_0(
        m2, p, n, 2,
    ));
    object!(m3, (Option<Box<[Option<Box<[i32]>>]>>), |m3| {
        temporary!(__tmp_3: Option<Box<[Option<Box<[i32]>>]>> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: Option<Box<[Option<Box<[i32]>>]>> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_3 = (m1).take());
            let _n1: i32 = n;
            let _p1: i32 = p;
            temporary!(__tmp_4 = (m2).take());
            let _n2: i32 = p;
            let _p2: i32 = n;
            matmul_1(
                m3,
                ParameterObject::bind(&mut __tmp_3),
                _n1,
                _p1,
                ParameterObject::bind(&mut __tmp_4),
                _n2,
                _p2,
            )
        })
    });
    assert!(
        ((*(((*(((m3)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr()
                as *mut Option<Box<[i32]>>)
            .add((0_usize))
            .bind_lvalue())
        .as_ptr() as *mut Option<Box<[i32]>>))
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add((0_usize))
            .bind_lvalue())
        .as_ptr() as *mut i32))
            == (20))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
