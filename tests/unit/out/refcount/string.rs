extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn counted_string_0(__return: Ptr<Vec<i8>>, calls: LvalueRef<i32>) {
    let calls = calls.as_pointer();
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
        __bytes.push(0);
        (__return.clone()).write(__bytes)
    };
    return;
}
pub fn counted_ref_1(s: LvalueRef<Vec<i8>>, calls: LvalueRef<i32>) -> LvalueRef<Vec<i8>> {
    let s = s.as_pointer();
    let calls = calls.as_pointer();
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    return LvalueRef::bind((s).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(empty, (Vec<i8>), |empty| (empty.clone()).write(vec![0]));
    assert!(({ (((*empty.borrow()).len() - 1) == 0_usize) }));
    object!(s1, (Vec<i8>), |s1| {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
        __bytes.push(0);
        (s1.clone()).write(__bytes)
    });
    assert!(({ (((*s1.borrow()).len() - 1) == 5_usize) }));
    assert!(({ (((*s1.borrow()).len() - 1) == ((*s1.borrow()).len() - 1)) }));
    assert!((({ (*s1.borrow())[0_usize] } as i32) == (('h' as i8) as i32)));
    assert!((({ (*s1.borrow())[1_usize] } as i32) == (('e' as i8) as i32)));
    assert!((({ (*s1.borrow())[2_usize] } as i32) == (('l' as i8) as i32)));
    assert!((({ (*s1.borrow())[3_usize] } as i32) == (('l' as i8) as i32)));
    assert!((({ (*s1.borrow())[4_usize] } as i32) == (('o' as i8) as i32)));
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"hello"))
                .with_c_str(|__s| (*s1.borrow())[..(*s1.borrow()).len().saturating_sub(1)] == *__s)
        })
    );
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"world"))
                .with_c_str(|__s| (*s1.borrow())[..(*s1.borrow()).len().saturating_sub(1)] != *__s)
        })
    );
    assert!(
        ({
            !((Ptr::<i8>::from_string_literal(b"hello"))
                .with_c_str(|__s| (*s1.borrow())[..(*s1.borrow()).len().saturating_sub(1)] != *__s))
        })
    );
    let mut p1: Ptr<i8> = (s1.decay());
    assert!((((elem!(p1, 0).read()) as i32) == (('h' as i8) as i32)));
    assert!((((elem!(p1, 1).read()) as i32) == (('e' as i8) as i32)));
    assert!((((elem!(p1, 2).read()) as i32) == (('l' as i8) as i32)));
    assert!((((elem!(p1, 3).read()) as i32) == (('l' as i8) as i32)));
    assert!((((elem!(p1, 4).read()) as i32) == (('o' as i8) as i32)));
    object!(s2, (Vec<i8>), |s2| (s2.clone()).write(
        vec![('a' as i8); (10_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect(),
    ));
    let mut p2: Ptr<i8> = (s2.decay());
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((*s2.borrow()).len() - 1)) {
            'for_body: {
                assert!(
                    ((((elem!(p2, i).read()) as i32) == (('a' as i8) as i32))
                        && (({ (*s2.borrow())[(i as usize)] } as i32) == (('a' as i8) as i32)))
                );
            }
            i.prefix_inc();
        }
    }
    assert!(({ (((*s2.borrow()).len() - 1) == 10_usize) }));
    assert!(({ (((*s2.borrow()).len() - 1) == ((*s2.borrow()).len() - 1)) }));
    (*s2.borrow_mut())[0_usize] = ('b' as i8);
    (*s2.borrow_mut())[1_usize] = ('c' as i8);
    assert!((({ (*s2.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*s2.borrow())[1_usize] } as i32) == (('c' as i8) as i32)));
    {
        let mut i: u32 = 2_u32;
        'loop_: while ((i as usize) < ((*s2.borrow()).len() - 1)) {
            'for_body: {
                assert!(
                    ((((elem!(p2, i).read()) as i32) == (('a' as i8) as i32))
                        && (({ (*s2.borrow())[(i as usize)] } as i32) == (('a' as i8) as i32)))
                );
            }
            i.prefix_inc();
        }
    }
    object!(s3, (Vec<i8>), |s3| (s3.clone()).write(
        (s2.as_pointer()).with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [(2_usize)..::std::cmp::min((2_usize) + (5_usize), __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })
    ));
    assert!(({ (((*s3.borrow()).len() - 1) == 5_usize) }));
    assert!(({ (((*s3.borrow()).len() - 1) == ((*s3.borrow()).len() - 1)) }));
    let mut p3: Ptr<i8> = (s3.decay());
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((*s3.borrow()).len() - 1)) {
            'for_body: {
                assert!(
                    ({ ((elem!(p3, i).read()) as i32) } == {
                        ({ (*s3.borrow())[(i as usize)] } as i32)
                    })
                );
            }
            i.prefix_inc();
        }
    }
    object!(s4, (Vec<i8>), |s4| {
        let mut __tmp_0 = {
            (Ptr::<i8>::from_string_literal(b"l")).with_c_str(|__lookup| {
                (*s1.borrow())
                    .iter()
                    .take((*s1.borrow()).len().saturating_sub(1))
                    .rposition(|&x| __lookup.contains(&x))
                    .unwrap_or(usize::MAX)
            })
        };
        (s4.clone()).write((s1.as_pointer()).with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [(1_usize)..::std::cmp::min((1_usize) + (__tmp_0), __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        }))
    });
    assert!(({ (((*s4.borrow()).len() - 1) == 3_usize) }));
    assert!(({ (((*s4.borrow()).len() - 1) == ((*s4.borrow()).len() - 1)) }));
    let mut p4: Ptr<i8> = (s4.decay());
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((*s4.borrow()).len() - 1)) {
            'for_body: {
                assert!(
                    ({ ((elem!(p4, i).read()) as i32) } == {
                        ({ (*s4.borrow())[(i as usize)] } as i32)
                    })
                );
            }
            i.prefix_inc();
        }
    }
    object!(s5, (Vec<i8>), |s5| {
        let mut r = ({ (*s1.borrow()).clone() });
        r.pop();
        (Ptr::<i8>::from_string_literal(b", world")).with_c_str(|__s| r.extend_from_slice(__s));
        r.push(0);
        (s5.clone()).write(r)
    });
    assert!(({ (((*s5.borrow()).len() - 1) == 12_usize) }));
    assert!(({ (((*s5.borrow()).len() - 1) == ((*s5.borrow()).len() - 1)) }));
    let mut p5: Ptr<i8> = (s5.decay());
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((*s5.borrow()).len() - 1)) {
            'for_body: {
                assert!(
                    ({ ((elem!(p5, i).read()) as i32) } == {
                        ({ (*s5.borrow())[(i as usize)] } as i32)
                    })
                );
            }
            i.prefix_inc();
        }
    }
    let arr: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ('b' as i8),
        ('a' as i8),
        ('r' as i8),
        (' ' as i8),
        ('f' as i8),
        ('o' as i8),
        ('o' as i8),
    ])));
    object!(string, (Vec<i8>), |string| {
        let mut __v = Vec::with_capacity((3_usize) + 1);
        (arr.decay()).with_slice((3_usize), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        (string.clone()).write(__v)
    });
    assert!(({ (((*string.borrow()).len() - 1) == 3_usize) }));
    assert!((({ (*string.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*string.borrow())[1_usize] } as i32) == (('a' as i8) as i32)));
    assert!((({ (*string.borrow())[2_usize] } as i32) == (('r' as i8) as i32)));
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"bar")).with_c_str(|__s| {
                (*string.borrow())[..(*string.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    string.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).resize((3_usize) as usize, 0);
        (*__b0).push(0)
    });
    assert!(({ (((*string.borrow()).len() - 1) == 3_usize) }));
    assert!((({ (*string.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*string.borrow())[1_usize] } as i32) == (('a' as i8) as i32)));
    assert!((({ (*string.borrow())[2_usize] } as i32) == (('r' as i8) as i32)));
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"bar")).with_c_str(|__s| {
                (*string.borrow())[..(*string.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    string.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).resize((5_usize) as usize, 0);
        (*__b0).push(0)
    });
    assert!(({ (((*string.borrow()).len() - 1) == 5_usize) }));
    assert!((({ (*string.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*string.borrow())[1_usize] } as i32) == (('a' as i8) as i32)));
    assert!((({ (*string.borrow())[2_usize] } as i32) == (('r' as i8) as i32)));
    assert!((({ (*string.borrow())[3_usize] } as i32) == 0));
    assert!((({ (*string.borrow())[4_usize] } as i32) == 0));
    (*string.borrow_mut())[3_usize] = ('a' as i8);
    (*string.borrow_mut())[4_usize] = ('b' as i8);
    assert!((({ (*string.borrow())[3_usize] } as i32) == (('a' as i8) as i32)));
    assert!((({ (*string.borrow())[4_usize] } as i32) == (('b' as i8) as i32)));
    (*string.borrow_mut())[3_usize] = 0_i8;
    (*string.borrow_mut())[4_usize] = 0_i8;
    string.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).resize((4_usize) as usize, 0);
        (*__b0).push(0)
    });
    assert!(({ (((*string.borrow()).len() - 1) == 4_usize) }));
    assert!((({ (*string.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*string.borrow())[1_usize] } as i32) == (('a' as i8) as i32)));
    assert!((({ (*string.borrow())[2_usize] } as i32) == (('r' as i8) as i32)));
    assert!((({ (*string.borrow())[3_usize] } as i32) == 0));
    object!(result, (Vec<i8>), |result| {
        let mut r = ({ (*string.borrow()).clone() });
        r.pop();
        (Ptr::<i8>::from_string_literal(b" foo")).with_c_str(|__s| r.extend_from_slice(__s));
        r.push(0);
        (result.clone()).write(r)
    });
    assert!(({ (((*result.borrow()).len() - 1) == 8_usize) }));
    assert!((({ (*result.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*result.borrow())[1_usize] } as i32) == (('a' as i8) as i32)));
    assert!((({ (*result.borrow())[2_usize] } as i32) == (('r' as i8) as i32)));
    assert!((({ (*result.borrow())[3_usize] } as i32) == 0));
    assert!((({ (*result.borrow())[4_usize] } as i32) == ((' ' as i8) as i32)));
    assert!((({ (*result.borrow())[5_usize] } as i32) == (('f' as i8) as i32)));
    assert!((({ (*result.borrow())[6_usize] } as i32) == (('o' as i8) as i32)));
    assert!((({ (*result.borrow())[7_usize] } as i32) == (('o' as i8) as i32)));
    object!(substr_0, (Vec<i8>), |substr_0| (substr_0.clone()).write(
        (result.as_pointer()).with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [(5_usize)..::std::cmp::min((5_usize) + (3_usize), __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })
    ));
    assert!(({ (((*substr_0.borrow()).len() - 1) == 3_usize) }));
    assert!((({ (*substr_0.borrow())[0_usize] } as i32) == (('f' as i8) as i32)));
    assert!((({ (*substr_0.borrow())[1_usize] } as i32) == (('o' as i8) as i32)));
    assert!((({ (*substr_0.borrow())[2_usize] } as i32) == (('o' as i8) as i32)));
    object!(substr_1, (Vec<i8>), |substr_1| (substr_1.clone()).write(
        (result.as_pointer()).with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [(0_usize)..::std::cmp::min((0_usize) + (5_usize), __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })
    ));
    assert!(({ (((*substr_1.borrow()).len() - 1) == 5_usize) }));
    assert!((({ (*substr_1.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*substr_1.borrow())[1_usize] } as i32) == (('a' as i8) as i32)));
    assert!((({ (*substr_1.borrow())[2_usize] } as i32) == (('r' as i8) as i32)));
    assert!((({ (*substr_1.borrow())[3_usize] } as i32) == 0));
    assert!((({ (*substr_1.borrow())[4_usize] } as i32) == ((' ' as i8) as i32)));
    object!(substr_2, (Vec<i8>), |substr_2| (substr_2.clone()).write(
        (result.as_pointer()).with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [(0_usize)..::std::cmp::min((0_usize) + (15_usize), __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })
    ));
    assert!(({ (((*substr_2.borrow()).len() - 1) == 8_usize) }));
    assert!((({ (*substr_2.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*substr_2.borrow())[1_usize] } as i32) == (('a' as i8) as i32)));
    assert!((({ (*substr_2.borrow())[2_usize] } as i32) == (('r' as i8) as i32)));
    assert!((({ (*substr_2.borrow())[3_usize] } as i32) == 0));
    assert!((({ (*substr_2.borrow())[4_usize] } as i32) == ((' ' as i8) as i32)));
    assert!((({ (*substr_2.borrow())[5_usize] } as i32) == (('f' as i8) as i32)));
    assert!((({ (*substr_2.borrow())[6_usize] } as i32) == (('o' as i8) as i32)));
    assert!((({ (*substr_2.borrow())[7_usize] } as i32) == (('o' as i8) as i32)));
    let mut pos: usize = (Ptr::<i8>::from_string_literal(b"b")).with_c_str(|__lookup| {
        (*result.borrow())
            .iter()
            .take((*result.borrow()).len().saturating_sub(1))
            .rposition(|&x| __lookup.contains(&x))
            .unwrap_or(usize::MAX)
    });
    assert!((pos == 0_usize));
    pos = (Ptr::<i8>::from_string_literal(b"f")).with_c_str(|__lookup| {
        (*result.borrow())
            .iter()
            .take((*result.borrow()).len().saturating_sub(1))
            .rposition(|&x| __lookup.contains(&x))
            .unwrap_or(usize::MAX)
    });
    assert!((pos == 5_usize));
    pos = (Ptr::<i8>::from_string_literal(b"o")).with_c_str(|__lookup| {
        (*result.borrow())
            .iter()
            .take((*result.borrow()).len().saturating_sub(1))
            .rposition(|&x| __lookup.contains(&x))
            .unwrap_or(usize::MAX)
    });
    assert!((pos == 7_usize));
    pos = (Ptr::<i8>::from_string_literal(b"x")).with_c_str(|__lookup| {
        (*result.borrow())
            .iter()
            .take((*result.borrow()).len().saturating_sub(1))
            .rposition(|&x| __lookup.contains(&x))
            .unwrap_or(usize::MAX)
    });
    assert!((pos == ((-1_i64 as u64) as usize)));
    object!(bytes, (Vec<i8>), |bytes| {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a\xe9")).to_c_bytes();
        __bytes.push(0);
        (bytes.clone()).write(__bytes)
    });
    assert!(
        ({
            ((Ptr::<i8>::from_string_literal(b"\xe9")).with_c_str(|__lookup| {
                (*bytes.borrow())
                    .iter()
                    .take((*bytes.borrow()).len().saturating_sub(1))
                    .rposition(|&x| __lookup.contains(&x))
                    .unwrap_or(usize::MAX)
            }) == 1_usize)
        })
    );
    assert!(
        ({
            ((Ptr::<i8>::from_string_literal(b"\xc3")).with_c_str(|__lookup| {
                (*bytes.borrow())
                    .iter()
                    .take((*bytes.borrow()).len().saturating_sub(1))
                    .rposition(|&x| __lookup.contains(&x))
                    .unwrap_or(usize::MAX)
            }) == ((-1_i64 as u64) as usize))
        })
    );
    pos = {
        let __hay = &(*result.borrow())[..(*result.borrow()).len().saturating_sub(1)];
        (Ptr::<i8>::from_string_literal(b"f")).with_c_str(|__needle| {
            ((0_usize)..=__hay.len().saturating_sub(__needle.len()))
                .find(|&__i| __hay[__i..].starts_with(__needle))
                .unwrap_or(usize::MAX)
        })
    };
    assert!((pos == 5_usize));
    pos = {
        let __hay = &(*result.borrow())[..(*result.borrow()).len().saturating_sub(1)];
        (Ptr::<i8>::from_string_literal(b"oo")).with_c_str(|__needle| {
            ((0_usize)..=__hay.len().saturating_sub(__needle.len()))
                .find(|&__i| __hay[__i..].starts_with(__needle))
                .unwrap_or(usize::MAX)
        })
    };
    assert!((pos == 6_usize));
    pos = {
        let __hay = &(*result.borrow())[..(*result.borrow()).len().saturating_sub(1)];
        (Ptr::<i8>::from_string_literal(b"x")).with_c_str(|__needle| {
            ((0_usize)..=__hay.len().saturating_sub(__needle.len()))
                .find(|&__i| __hay[__i..].starts_with(__needle))
                .unwrap_or(usize::MAX)
        })
    };
    assert!((pos == ((-1_i64 as u64) as usize)));
    object!(string_to_cast, (Vec<i8>), |string_to_cast| {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"cast")).to_c_bytes();
        __bytes.push(0);
        (string_to_cast.clone()).write(__bytes)
    });
    let mut output_data: Ptr<u8> =
        (string_to_cast.decay().offset(0_usize)).reinterpret_cast::<u8>();
    assert!((((output_data.read()) as i32) == (('c' as i8) as i32)));
    assert!((((elem!(output_data, 1).read()) as i32) == (('a' as i8) as i32)));
    assert!((((elem!(output_data, 2).read()) as i32) == (('s' as i8) as i32)));
    assert!((((elem!(output_data, 3).read()) as i32) == (('t' as i8) as i32)));
    let mut diff: i64 = (-3_i32 as i64);
    assert!((diff < 0_i64));
    diff += 6_i64;
    assert!((diff == 3_i64));
    let mut substr_pos: usize = 1_usize;
    object!(once, (Vec<i8>), |once| {
        let mut __tmp_1 = { substr_pos.postfix_inc() };
        (once.clone()).write((s1.as_pointer()).with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [(__tmp_1)..::std::cmp::min((__tmp_1) + (2_usize), __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        }))
    });
    printf!(b"position: %s %zu\n", (once.decay()), substr_pos);
    let mut substr_count: usize = 2_usize;
    {
        (*once.borrow_mut()) = ({
            let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let mut __tmp_2 = { substr_count.postfix_inc() };
                (__v.as_pointer()).write((s1.as_pointer()).with(|__s: &Vec<i8>| {
                    let mut __tmp1 = __s[(1_usize)
                        ..::std::cmp::min((1_usize) + (__tmp_2), __s.len().saturating_sub(1))]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                }))
            };
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
    };
    printf!(b"count: %s %zu\n", (once.decay()), substr_count);
    let receiver_calls: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*once.borrow_mut()) = ({
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(
                    (temporary!(
                        __tmp_3,
                        ({
                            counted_string_0(
                                __tmp_3.as_pointer(),
                                LvalueRef::bind(receiver_calls.as_pointer()),
                            )
                        })
                    ))
                    .with(|__s: &Vec<i8>| {
                        let mut __tmp1 = __s[(1_usize)
                            ..::std::cmp::min((1_usize) + (2_usize), __s.len().saturating_sub(1))]
                            .to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            });
        }
    };
    printf!(
        b"receiver: %s %d\n",
        (once.decay()),
        (*receiver_calls.borrow())
    );
    let ref_calls: Value<i32> = Rc::new(RefCell::new(0));
    object!(target, (Vec<i8>), |target| {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
        __bytes.push(0);
        (target.clone()).write(__bytes)
    });
    match (({
        counted_ref_1(
            LvalueRef::bind(target.as_pointer()),
            LvalueRef::bind(ref_calls.as_pointer()),
        )
    })
    .as_pointer(),)
    {
        (__tmp_4,) => __tmp_4.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((1_usize) as usize, 0);
            (*__b0).push(0)
        }),
    };
    match (({
        counted_ref_1(
            LvalueRef::bind(target.as_pointer()),
            LvalueRef::bind(ref_calls.as_pointer()),
        )
    })
    .as_pointer(),)
    {
        (__tmp_5,) => {
            if (0_usize) >= (*__tmp_5.upgrade().deref()).len() - 1 {
                panic!("out of bounds access")
            }
            __tmp_5.decay().offset((0_usize) as isize)
        }
    }
    .write(('A' as i8));
    printf!(
        b"reference receiver: %s %d\n",
        (target.decay()),
        (*ref_calls.borrow())
    );
    {
        temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"copy: %s\n",
            (temporary!(
                __tmp_6,
                Constructor::construct(
                    (__tmp_6.as_pointer()),
                    ((target.as_pointer()).bind_lvalue_const(),)
                )
            )
            .decay())
        )
    };
    let targets: Value<Box<[Vec<i8>]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"cd")).to_c_bytes();
            __bytes.push(0);
            (targets.as_pointer().decay().offset(0)).write(__bytes)
        };
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"ef")).to_c_bytes();
            __bytes.push(0);
            (targets.as_pointer().decay().offset(1)).write(__bytes)
        };
    };
    let _dtor_targets = DestroyGuard::new(&targets);
    let mut target_index: i32 = 0;
    match (targets.decay().offset(target_index.postfix_inc()),) {
        (__tmp_7,) => __tmp_7.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((1_usize) as usize, 0);
            (*__b0).push(0)
        }),
    };
    printf!(
        b"element receiver: %s %s %d\n",
        (targets.decay().offset(0).decay()),
        (targets.decay().offset(1).decay()),
        target_index
    );
    object!(chained, (Vec<i8>), |chained| (chained.clone())
        .write(vec![0]));
    {
        {
            ({
                let mut __tmp_8 = { (*target.borrow()).clone() };
                (*chained.borrow_mut()) = (__tmp_8);
            });
            chained.with_mut(|__b0| {
                (*__b0).pop();
                (Ptr::<i8>::from_string_literal(b"bc"))
                    .with_slice((2_usize), |__s| (*__b0).extend_from_slice(__s));
                (*__b0).push(0);
            })
        };
        chained.with_mut(|__b0| {
            let __end = std::cmp::min((0_usize) + (1_usize), (*__b0).len().saturating_sub(1));
            (Ptr::<i8>::from_string_literal(b"X")).with_slice((1_usize), |__s| {
                (*__b0).splice((0_usize)..__end, __s.iter().copied());
            });
        })
    };
    assert!(
        ({
            ((Ptr::<i8>::from_string_literal(b"Xbc")).with_c_str(|__s| {
                (*chained.borrow())[..(*chained.borrow()).len().saturating_sub(1)] == *__s
            })) && ((Ptr::<i8>::from_string_literal(b"A")).with_c_str(|__s| {
                (*target.borrow())[..(*target.borrow()).len().saturating_sub(1)] == *__s
            }))
        })
    );
    {
        ({
            (*chained.borrow_mut()) = ({ std::mem::replace(&mut (*once.borrow_mut()), vec![0]) });
        });
        chained.with_mut(|__b0| {
            (*__b0).pop();
            (Ptr::<i8>::from_string_literal(b"!"))
                .with_slice((1_usize), |__s| (*__b0).extend_from_slice(__s));
            (*__b0).push(0);
        })
    };
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"el!")).with_c_str(|__s| {
                (*chained.borrow())[..(*chained.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    object!(self_, (Vec<i8>), |self_| {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
        __bytes.push(0);
        (self_.clone()).write(__bytes)
    });
    let self_ptr: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new((self_.as_pointer())));
    {
        let mut __tmp_9 = { { (*self_.borrow())[0_usize] } };
        self_.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + (2_usize), (__tmp_9));
            (*__b0).push(0);
        })
    };
    {
        let mut __tmp_10 = { (index!((*self_ptr.borrow()), 1_usize).read()) };
        (*self_ptr.borrow()).with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + (1_usize), (__tmp_10));
            (*__b0).push(0);
        })
    };
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"abaab")).with_c_str(|__s| {
                (*self_.borrow())[..(*self_.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    {
        (*self_ptr.borrow()).with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + (1_usize), ('c' as i8));
            (*__b0).push(0);
        });
        (*self_ptr.borrow()).with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + (1_usize), ('d' as i8));
            (*__b0).push(0);
        })
    };
    let self_ref: Ptr<Vec<i8>> = self_.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).resize((*__b0).len() + (1_usize), ('e' as i8));
        (*__b0).push(0);
        self_.as_pointer()
    });
    self_ref.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).resize((*__b0).len() + (1_usize), ('f' as i8));
        (*__b0).push(0);
    });
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"abaabcdef")).with_c_str(|__s| {
                (*self_.borrow())[..(*self_.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    object!(local, (Vec<i8>), |local| {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
        __bytes.push(0);
        (local.clone()).write(__bytes)
    });
    {
        {
            let mut __tmp_11 = { { (*local.borrow())[0_usize] } };
            local.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).resize((*__b0).len() + (1_usize), (__tmp_11));
                (*__b0).push(0);
            })
        };
        local.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + (1_usize), ('y' as i8));
            (*__b0).push(0);
        })
    };
    {
        let mut __tmp_12 = { (*local.borrow()).clone() };
        (*local.borrow_mut()) = (__tmp_12);
    };
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"xxy")).with_c_str(|__s| {
                (*local.borrow())[..(*local.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    object!(pushed, (Vec<i8>), |pushed| {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
        __bytes.push(0);
        (pushed.clone()).write(__bytes)
    });
    pushed.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).push(('b' as i8));
        (*__b0).push(0)
    });
    {
        let mut __tmp_13 = { { (*pushed.borrow())[0_usize] } };
        pushed.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).push((__tmp_13));
            (*__b0).push(0)
        })
    };
    let mut pushed_ptr: Ptr<Vec<i8>> = (pushed.as_pointer());
    pushed_ptr.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).push(('c' as i8));
        (*__b0).push(0)
    });
    {
        let mut __tmp_14 = { (index!(pushed_ptr, 1_usize).read()) };
        pushed_ptr.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).push((__tmp_14));
            (*__b0).push(0)
        })
    };
    let pushed_ref: Ptr<Vec<i8>> = pushed.as_pointer();
    pushed_ref.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).push(('d' as i8));
        (*__b0).push(0)
    });
    assert!(
        ({
            ((Ptr::<i8>::from_string_literal(b"abacbd")).with_c_str(|__s| {
                (*pushed.borrow())[..(*pushed.borrow()).len().saturating_sub(1)] == *__s
            })) && (((*pushed.borrow()).len() - 1) == 6_usize)
        })
    );
    let mut t0: usize = ((*s1.borrow()).len() - 1);
    let mut t1: usize = (t0).wrapping_add(((p1.read()) as usize));
    let mut t2: usize = (t1).wrapping_add(((*s2.borrow()).len() - 1));
    let mut t3: usize = (t2).wrapping_add(((*s3.borrow()).len() - 1));
    let mut t4: usize = (t3).wrapping_add(((*s4.borrow()).len() - 1));
    assert!(({ ((t4).wrapping_add(((*s5.borrow()).len() - 1)) == 139_usize) }));
    {
        temporary!(__tmp_16: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_16,
                (__tmp_16.as_pointer()).write(
                    (-42_i32)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ),)
            {
                (__tmp_15,) => {
                    (Ptr::<i8>::from_string_literal(b"-42")).with_c_str(|__s| {
                        (*__tmp_15.upgrade().deref())
                            [..(*__tmp_15.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    {
        temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_18,
                (__tmp_18.as_pointer()).write(
                    (-9223372036854775807_i64 - 1_i64)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ),)
            {
                (__tmp_17,) => {
                    (Ptr::<i8>::from_string_literal(b"-9223372036854775808")).with_c_str(|__s| {
                        (*__tmp_17.upgrade().deref())
                            [..(*__tmp_17.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    {
        temporary!(__tmp_20: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_20,
                (__tmp_20.as_pointer()).write(
                    (1_i64 << 40)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ),)
            {
                (__tmp_19,) => {
                    (Ptr::<i8>::from_string_literal(b"1099511627776")).with_c_str(|__s| {
                        (*__tmp_19.upgrade().deref())
                            [..(*__tmp_19.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    {
        temporary!(__tmp_22: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_22,
                (__tmp_22.as_pointer()).write(
                    (4294967295_u32)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ),)
            {
                (__tmp_21,) => {
                    (Ptr::<i8>::from_string_literal(b"4294967295")).with_c_str(|__s| {
                        (*__tmp_21.upgrade().deref())
                            [..(*__tmp_21.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    {
        temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_24,
                (__tmp_24.as_pointer()).write(
                    (18446744073709551615_u64)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ),)
            {
                (__tmp_23,) => {
                    (Ptr::<i8>::from_string_literal(b"18446744073709551615")).with_c_str(|__s| {
                        (*__tmp_23.upgrade().deref())
                            [..(*__tmp_23.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    {
        temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_26,
                (__tmp_26.as_pointer()).write(
                    (0_u64)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ),)
            {
                (__tmp_25,) => {
                    (Ptr::<i8>::from_string_literal(b"0")).with_c_str(|__s| {
                        (*__tmp_25.upgrade().deref())
                            [..(*__tmp_25.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    {
        temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_28,
                (__tmp_28.as_pointer()).write(
                    libcc2rs::format_c(b"%f", &[VaArg::Double((1.5_f32) as f64)])
                        .into_iter()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ),)
            {
                (__tmp_27,) => {
                    (Ptr::<i8>::from_string_literal(b"1.500000")).with_c_str(|__s| {
                        (*__tmp_27.upgrade().deref())
                            [..(*__tmp_27.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    {
        temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_30,
                (__tmp_30.as_pointer()).write(
                    libcc2rs::format_c(b"%f", &[VaArg::Double((-0.25_f64) as f64)])
                        .into_iter()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ),)
            {
                (__tmp_29,) => {
                    (Ptr::<i8>::from_string_literal(b"-0.250000")).with_c_str(|__s| {
                        (*__tmp_29.upgrade().deref())
                            [..(*__tmp_29.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    object!(label, (Vec<i8>), |label| (label.clone()).write(
        (t0 as u64)
            .format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>(),
    ));
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"5")).with_c_str(|__s| {
                (*label.borrow())[..(*label.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    let mut five: i32 = (t0 as i32);
    let mut bits: u32 = 4294967280_u32;
    {
        temporary!(__tmp_32: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((match (temporary!(
                __tmp_32,
                (__tmp_32.as_pointer()).write(
                    (-five)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ),)
            {
                (__tmp_31,) => {
                    (Ptr::<i8>::from_string_literal(b"-5")).with_c_str(|__s| {
                        (*__tmp_31.upgrade().deref())
                            [..(*__tmp_31.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            }) && (match (temporary!(
                __tmp_34,
                (__tmp_34.as_pointer()).write(
                    (!bits)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ),)
            {
                (__tmp_33,) => {
                    (Ptr::<i8>::from_string_literal(b"15")).with_c_str(|__s| {
                        (*__tmp_33.upgrade().deref())
                            [..(*__tmp_33.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            }))
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
