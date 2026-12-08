extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn counted_string_0(calls: Ptr<i32>) -> Vec<i8> {
    PrefixIncrement::prefix_increment(((calls).clone()).bind_lvalue());
    return {
        let mut __bytes = Ptr::<i8>::from_string_literal(b"hello").to_c_bytes();
        __bytes.push(0);
        __bytes
    };
}
pub fn counted_ref_1(s: Ptr<Vec<i8>>, calls: Ptr<i32>) -> Ptr<Vec<i8>> {
    PrefixIncrement::prefix_increment(((calls).clone()).bind_lvalue());
    return (s).clone();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut empty: Vec<i8> = vec![0];
    assert!(((empty.len() - 1) == 0_usize));
    let s1: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"hello").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    assert!(({ (((*s1.borrow()).len() - 1) == 5_usize) }));
    assert!(({ (((*s1.borrow()).len() - 1) == ((*s1.borrow()).len() - 1)) }));
    assert!((({ (*s1.borrow())[0_usize] } as i32) == (('h' as i8) as i32)));
    assert!((({ (*s1.borrow())[1_usize] } as i32) == (('e' as i8) as i32)));
    assert!((({ (*s1.borrow())[2_usize] } as i32) == (('l' as i8) as i32)));
    assert!((({ (*s1.borrow())[3_usize] } as i32) == (('l' as i8) as i32)));
    assert!((({ (*s1.borrow())[4_usize] } as i32) == (('o' as i8) as i32)));
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"hello")
                .with_c_str(|__s| (*s1.borrow())[..(*s1.borrow()).len().saturating_sub(1)] == *__s)
        })
    );
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"world")
                .with_c_str(|__s| (*s1.borrow())[..(*s1.borrow()).len().saturating_sub(1)] != *__s)
        })
    );
    assert!(
        ({
            !(Ptr::<i8>::from_string_literal(b"hello")
                .with_c_str(|__s| (*s1.borrow())[..(*s1.borrow()).len().saturating_sub(1)] != *__s))
        })
    );
    let mut p1: Ptr<i8> = s1.decay();
    assert!((((elem!(p1, 0).read()) as i32) == (('h' as i8) as i32)));
    assert!((((elem!(p1, 1).read()) as i32) == (('e' as i8) as i32)));
    assert!((((elem!(p1, 2).read()) as i32) == (('l' as i8) as i32)));
    assert!((((elem!(p1, 3).read()) as i32) == (('l' as i8) as i32)));
    assert!((((elem!(p1, 4).read()) as i32) == (('o' as i8) as i32)));
    let s2: Value<Vec<i8>> = Rc::new(RefCell::new(
        vec![('a' as i8); (10_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect(),
    ));
    let mut p2: Ptr<i8> = s2.decay();
    {
        let i: Value<u32> = Rc::new(RefCell::new(0_u32));
        'loop_: while (((*i.borrow()) as usize) < ((*s2.borrow()).len() - 1)) {
            'for_body: {
                assert!(
                    ({
                        (((elem!(p2, (*i.borrow())).read()) as i32) == (('a' as i8) as i32))
                            && (({ (*s2.borrow())[((*i.borrow()) as usize)] } as i32)
                                == (('a' as i8) as i32))
                    })
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    assert!(({ (((*s2.borrow()).len() - 1) == 10_usize) }));
    assert!(({ (((*s2.borrow()).len() - 1) == ((*s2.borrow()).len() - 1)) }));
    (*s2.borrow_mut())[0_usize] = ('b' as i8);
    (*s2.borrow_mut())[1_usize] = ('c' as i8);
    assert!((({ (*s2.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*s2.borrow())[1_usize] } as i32) == (('c' as i8) as i32)));
    {
        let i: Value<u32> = Rc::new(RefCell::new(2_u32));
        'loop_: while (((*i.borrow()) as usize) < ((*s2.borrow()).len() - 1)) {
            'for_body: {
                assert!(
                    ({
                        (((elem!(p2, (*i.borrow())).read()) as i32) == (('a' as i8) as i32))
                            && (({ (*s2.borrow())[((*i.borrow()) as usize)] } as i32)
                                == (('a' as i8) as i32))
                    })
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let s3: Value<Vec<i8>> = Rc::new(RefCell::new(s2.as_pointer().with(|__s: &Vec<i8>| {
        let mut __tmp1 =
            __s[2_usize..::std::cmp::min(2_usize + 5_usize, __s.len().saturating_sub(1))].to_vec();
        __tmp1.push(0);
        __tmp1
    })));
    assert!(({ (((*s3.borrow()).len() - 1) == 5_usize) }));
    assert!(({ (((*s3.borrow()).len() - 1) == ((*s3.borrow()).len() - 1)) }));
    let mut p3: Ptr<i8> = s3.decay();
    {
        let i: Value<u32> = Rc::new(RefCell::new(0_u32));
        'loop_: while (((*i.borrow()) as usize) < ((*s3.borrow()).len() - 1)) {
            'for_body: {
                assert!(
                    ({
                        ({ ((elem!(p3, (*i.borrow())).read()) as i32) } == {
                            ({ (*s3.borrow())[((*i.borrow()) as usize)] } as i32)
                        })
                    })
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let s4: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __tmp_0 = {
            Ptr::<i8>::from_string_literal(b"l").with_c_str(|__lookup| {
                (*s1.borrow())
                    .iter()
                    .take((*s1.borrow()).len().saturating_sub(1))
                    .rposition(|&x| __lookup.contains(&x))
                    .unwrap_or(usize::MAX)
            })
        };
        s1.as_pointer().with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [1_usize..::std::cmp::min(1_usize + __tmp_0, __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })
    }));
    assert!(({ (((*s4.borrow()).len() - 1) == 3_usize) }));
    assert!(({ (((*s4.borrow()).len() - 1) == ((*s4.borrow()).len() - 1)) }));
    let mut p4: Ptr<i8> = s4.decay();
    {
        let i: Value<u32> = Rc::new(RefCell::new(0_u32));
        'loop_: while (((*i.borrow()) as usize) < ((*s4.borrow()).len() - 1)) {
            'for_body: {
                assert!(
                    ({
                        ({ ((elem!(p4, (*i.borrow())).read()) as i32) } == {
                            ({ (*s4.borrow())[((*i.borrow()) as usize)] } as i32)
                        })
                    })
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let s5: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut r = ({ (*s1.borrow()).clone() });
        r.pop();
        Ptr::<i8>::from_string_literal(b", world").with_c_str(|__s| r.extend_from_slice(__s));
        r.push(0);
        r
    }));
    assert!(({ (((*s5.borrow()).len() - 1) == 12_usize) }));
    assert!(({ (((*s5.borrow()).len() - 1) == ((*s5.borrow()).len() - 1)) }));
    let mut p5: Ptr<i8> = s5.decay();
    {
        let i: Value<u32> = Rc::new(RefCell::new(0_u32));
        'loop_: while (((*i.borrow()) as usize) < ((*s5.borrow()).len() - 1)) {
            'for_body: {
                assert!(
                    ({
                        ({ ((elem!(p5, (*i.borrow())).read()) as i32) } == {
                            ({ (*s5.borrow())[((*i.borrow()) as usize)] } as i32)
                        })
                    })
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let arr: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::new([
        ('b' as i8),
        ('a' as i8),
        ('r' as i8),
        (' ' as i8),
        ('f' as i8),
        ('o' as i8),
        ('o' as i8),
    ])));
    let mut string: Vec<i8> = {
        let mut __v = Vec::with_capacity(3_usize + 1);
        arr.decay()
            .with_slice(3_usize, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    };
    assert!(((string.len() - 1) == 3_usize));
    assert!(((string[0_usize] as i32) == (('b' as i8) as i32)));
    assert!(((string[1_usize] as i32) == (('a' as i8) as i32)));
    assert!(((string[2_usize] as i32) == (('r' as i8) as i32)));
    assert!(
        Ptr::<i8>::from_string_literal(b"bar")
            .with_c_str(|__s| string[..string.len().saturating_sub(1)] == *__s)
    );
    {
        string.pop();
        string.resize((3_usize) as usize, 0);
        string.push(0)
    };
    assert!(((string.len() - 1) == 3_usize));
    assert!(((string[0_usize] as i32) == (('b' as i8) as i32)));
    assert!(((string[1_usize] as i32) == (('a' as i8) as i32)));
    assert!(((string[2_usize] as i32) == (('r' as i8) as i32)));
    assert!(
        Ptr::<i8>::from_string_literal(b"bar")
            .with_c_str(|__s| string[..string.len().saturating_sub(1)] == *__s)
    );
    {
        string.pop();
        string.resize((5_usize) as usize, 0);
        string.push(0)
    };
    assert!(((string.len() - 1) == 5_usize));
    assert!(((string[0_usize] as i32) == (('b' as i8) as i32)));
    assert!(((string[1_usize] as i32) == (('a' as i8) as i32)));
    assert!(((string[2_usize] as i32) == (('r' as i8) as i32)));
    assert!(((string[3_usize] as i32) == 0));
    assert!(((string[4_usize] as i32) == 0));
    string[3_usize] = ('a' as i8);
    string[4_usize] = ('b' as i8);
    assert!(((string[3_usize] as i32) == (('a' as i8) as i32)));
    assert!(((string[4_usize] as i32) == (('b' as i8) as i32)));
    string[3_usize] = 0_i8;
    string[4_usize] = 0_i8;
    {
        string.pop();
        string.resize((4_usize) as usize, 0);
        string.push(0)
    };
    assert!(((string.len() - 1) == 4_usize));
    assert!(((string[0_usize] as i32) == (('b' as i8) as i32)));
    assert!(((string[1_usize] as i32) == (('a' as i8) as i32)));
    assert!(((string[2_usize] as i32) == (('r' as i8) as i32)));
    assert!(((string[3_usize] as i32) == 0));
    let result: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut r = (string).clone();
        r.pop();
        Ptr::<i8>::from_string_literal(b" foo").with_c_str(|__s| r.extend_from_slice(__s));
        r.push(0);
        r
    }));
    assert!(({ (((*result.borrow()).len() - 1) == 8_usize) }));
    assert!((({ (*result.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*result.borrow())[1_usize] } as i32) == (('a' as i8) as i32)));
    assert!((({ (*result.borrow())[2_usize] } as i32) == (('r' as i8) as i32)));
    assert!((({ (*result.borrow())[3_usize] } as i32) == 0));
    assert!((({ (*result.borrow())[4_usize] } as i32) == ((' ' as i8) as i32)));
    assert!((({ (*result.borrow())[5_usize] } as i32) == (('f' as i8) as i32)));
    assert!((({ (*result.borrow())[6_usize] } as i32) == (('o' as i8) as i32)));
    assert!((({ (*result.borrow())[7_usize] } as i32) == (('o' as i8) as i32)));
    let mut substr_0: Vec<i8> = result.as_pointer().with(|__s: &Vec<i8>| {
        let mut __tmp1 =
            __s[5_usize..::std::cmp::min(5_usize + 3_usize, __s.len().saturating_sub(1))].to_vec();
        __tmp1.push(0);
        __tmp1
    });
    assert!(((substr_0.len() - 1) == 3_usize));
    assert!(((substr_0[0_usize] as i32) == (('f' as i8) as i32)));
    assert!(((substr_0[1_usize] as i32) == (('o' as i8) as i32)));
    assert!(((substr_0[2_usize] as i32) == (('o' as i8) as i32)));
    let mut substr_1: Vec<i8> = result.as_pointer().with(|__s: &Vec<i8>| {
        let mut __tmp1 =
            __s[0_usize..::std::cmp::min(0_usize + 5_usize, __s.len().saturating_sub(1))].to_vec();
        __tmp1.push(0);
        __tmp1
    });
    assert!(((substr_1.len() - 1) == 5_usize));
    assert!(((substr_1[0_usize] as i32) == (('b' as i8) as i32)));
    assert!(((substr_1[1_usize] as i32) == (('a' as i8) as i32)));
    assert!(((substr_1[2_usize] as i32) == (('r' as i8) as i32)));
    assert!(((substr_1[3_usize] as i32) == 0));
    assert!(((substr_1[4_usize] as i32) == ((' ' as i8) as i32)));
    let mut substr_2: Vec<i8> = result.as_pointer().with(|__s: &Vec<i8>| {
        let mut __tmp1 =
            __s[0_usize..::std::cmp::min(0_usize + 15_usize, __s.len().saturating_sub(1))].to_vec();
        __tmp1.push(0);
        __tmp1
    });
    assert!(((substr_2.len() - 1) == 8_usize));
    assert!(((substr_2[0_usize] as i32) == (('b' as i8) as i32)));
    assert!(((substr_2[1_usize] as i32) == (('a' as i8) as i32)));
    assert!(((substr_2[2_usize] as i32) == (('r' as i8) as i32)));
    assert!(((substr_2[3_usize] as i32) == 0));
    assert!(((substr_2[4_usize] as i32) == ((' ' as i8) as i32)));
    assert!(((substr_2[5_usize] as i32) == (('f' as i8) as i32)));
    assert!(((substr_2[6_usize] as i32) == (('o' as i8) as i32)));
    assert!(((substr_2[7_usize] as i32) == (('o' as i8) as i32)));
    let mut pos: usize = Ptr::<i8>::from_string_literal(b"b").with_c_str(|__lookup| {
        (*result.borrow())
            .iter()
            .take((*result.borrow()).len().saturating_sub(1))
            .rposition(|&x| __lookup.contains(&x))
            .unwrap_or(usize::MAX)
    });
    assert!((pos == 0_usize));
    pos = Ptr::<i8>::from_string_literal(b"f").with_c_str(|__lookup| {
        (*result.borrow())
            .iter()
            .take((*result.borrow()).len().saturating_sub(1))
            .rposition(|&x| __lookup.contains(&x))
            .unwrap_or(usize::MAX)
    });
    assert!((pos == 5_usize));
    pos = Ptr::<i8>::from_string_literal(b"o").with_c_str(|__lookup| {
        (*result.borrow())
            .iter()
            .take((*result.borrow()).len().saturating_sub(1))
            .rposition(|&x| __lookup.contains(&x))
            .unwrap_or(usize::MAX)
    });
    assert!((pos == 7_usize));
    pos = Ptr::<i8>::from_string_literal(b"x").with_c_str(|__lookup| {
        (*result.borrow())
            .iter()
            .take((*result.borrow()).len().saturating_sub(1))
            .rposition(|&x| __lookup.contains(&x))
            .unwrap_or(usize::MAX)
    });
    assert!((pos == ((-1_i64 as u64) as usize)));
    let mut bytes: Vec<i8> = {
        let mut __bytes = Ptr::<i8>::from_string_literal(b"a\xe9").to_c_bytes();
        __bytes.push(0);
        __bytes
    };
    assert!(
        (Ptr::<i8>::from_string_literal(b"\xe9").with_c_str(|__lookup| {
            bytes
                .iter()
                .take(bytes.len().saturating_sub(1))
                .rposition(|&x| __lookup.contains(&x))
                .unwrap_or(usize::MAX)
        }) == 1_usize)
    );
    assert!(
        (Ptr::<i8>::from_string_literal(b"\xc3").with_c_str(|__lookup| {
            bytes
                .iter()
                .take(bytes.len().saturating_sub(1))
                .rposition(|&x| __lookup.contains(&x))
                .unwrap_or(usize::MAX)
        }) == ((-1_i64 as u64) as usize))
    );
    pos = {
        let __hay = &(*result.borrow())[..(*result.borrow()).len().saturating_sub(1)];
        Ptr::<i8>::from_string_literal(b"f").with_c_str(|__needle| {
            (0_usize..=__hay.len().saturating_sub(__needle.len()))
                .find(|&__i| __hay[__i..].starts_with(__needle))
                .unwrap_or(usize::MAX)
        })
    };
    assert!((pos == 5_usize));
    pos = {
        let __hay = &(*result.borrow())[..(*result.borrow()).len().saturating_sub(1)];
        Ptr::<i8>::from_string_literal(b"oo").with_c_str(|__needle| {
            (0_usize..=__hay.len().saturating_sub(__needle.len()))
                .find(|&__i| __hay[__i..].starts_with(__needle))
                .unwrap_or(usize::MAX)
        })
    };
    assert!((pos == 6_usize));
    pos = {
        let __hay = &(*result.borrow())[..(*result.borrow()).len().saturating_sub(1)];
        Ptr::<i8>::from_string_literal(b"x").with_c_str(|__needle| {
            (0_usize..=__hay.len().saturating_sub(__needle.len()))
                .find(|&__i| __hay[__i..].starts_with(__needle))
                .unwrap_or(usize::MAX)
        })
    };
    assert!((pos == ((-1_i64 as u64) as usize)));
    let string_to_cast: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"cast").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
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
    let substr_pos: Value<usize> = Rc::new(RefCell::new(1_usize));
    let once: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __tmp_1 = {
            {
                let __v: Value<usize> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (substr_pos.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        s1.as_pointer().with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [__tmp_1..::std::cmp::min(__tmp_1 + 2_usize, __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })
    }));
    printf!(b"position: %s %zu\n", once.decay(), (*substr_pos.borrow()));
    let substr_count: Value<usize> = Rc::new(RefCell::new(2_usize));
    {
        (*once.borrow_mut()) = {
            let mut __tmp_2 = {
                {
                    let __v: Value<usize> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    PostfixIncrement::postfix_increment(
                        Ptr::clone(&__v.as_pointer()),
                        (substr_count.as_pointer()).bind_lvalue(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            s1.as_pointer().with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s
                    [1_usize..::std::cmp::min(1_usize + __tmp_2, __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            })
        };
    };
    printf!(b"count: %s %zu\n", once.decay(), (*substr_count.borrow()));
    let receiver_calls: Value<i32> = Rc::new(RefCell::new(0));
    {
        (*once.borrow_mut()) = Rc::new(RefCell::new(
            ({ counted_string_0(receiver_calls.as_pointer()) }),
        ))
        .as_pointer()
        .with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [1_usize..::std::cmp::min(1_usize + 2_usize, __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        });
    };
    printf!(
        b"receiver: %s %d\n",
        once.decay(),
        (*receiver_calls.borrow())
    );
    let ref_calls: Value<i32> = Rc::new(RefCell::new(0));
    let target: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"ab").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    match (({ counted_ref_1(target.as_pointer(), ref_calls.as_pointer()) }),) {
        (__tmp_3,) => __tmp_3.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((1_usize) as usize, 0);
            (*__b0).push(0)
        }),
    };
    match (({ counted_ref_1(target.as_pointer(), ref_calls.as_pointer()) }),) {
        (__tmp_4,) => {
            if 0_usize >= (*__tmp_4.upgrade().deref()).len() - 1 {
                panic!("out of bounds access")
            }
            __tmp_4.decay().offset((0_usize) as isize)
        }
    }
    .write(('A' as i8));
    printf!(
        b"reference receiver: %s %d\n",
        target.decay(),
        (*ref_calls.borrow())
    );
    printf!(
        b"copy: %s\n",
        Rc::new(RefCell::new((*target.borrow()).clone())).decay()
    );
    let targets: Value<Box<[Vec<i8>]>> = Rc::new(RefCell::new(Box::new([
        {
            let mut __bytes = Ptr::<i8>::from_string_literal(b"cd").to_c_bytes();
            __bytes.push(0);
            __bytes
        },
        {
            let mut __bytes = Ptr::<i8>::from_string_literal(b"ef").to_c_bytes();
            __bytes.push(0);
            __bytes
        },
    ])));
    let target_index: Value<i32> = Rc::new(RefCell::new(0));
    match (targets.decay().offset({
        let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PostfixIncrement::postfix_increment(
            Ptr::clone(&__v.as_pointer()),
            (target_index.as_pointer()).bind_lvalue(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }),)
    {
        (__tmp_5,) => __tmp_5.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((1_usize) as usize, 0);
            (*__b0).push(0)
        }),
    };
    printf!(
        b"element receiver: %s %s %d\n",
        targets.decay().offset(0).decay(),
        targets.decay().offset(1).decay(),
        (*target_index.borrow())
    );
    (*receiver_calls.borrow_mut()) = 0;
    let mut before_end: i8 = {
        let __tmp_6: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (Indirection::indirection(
            ({
                {
                    let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                    Subtraction::subtraction(
                        (__tmp_6.as_pointer()),
                        (Rc::new(RefCell::new(RandomAccessIterator::Vec(
                            Rc::new(RefCell::new(
                                ({ counted_string_0(receiver_calls.as_pointer()) }),
                            ))
                            .decay()
                            .to_last(),
                        )))
                        .as_pointer())
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                };
                __tmp_6.as_pointer()
            })
            .bind_lvalue_const(),
        )
        .as_pointer()
        .read())
    };
    printf!(
        b"temporary end: %c %d\n",
        (before_end as i32),
        (*receiver_calls.borrow())
    );
    let chained: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    {
        {
            ({
                let mut __tmp_7 = { (*target.borrow()).clone() };
                (*chained.borrow_mut()) = __tmp_7;
            });
            chained.with_mut(|__b0| {
                (*__b0).pop();
                Ptr::<i8>::from_string_literal(b"bc")
                    .with_slice(2_usize, |__s| (*__b0).extend_from_slice(__s));
                (*__b0).push(0);
            })
        };
        chained.with_mut(|__b0| {
            let __end = std::cmp::min(0_usize + 1_usize, (*__b0).len().saturating_sub(1));
            Ptr::<i8>::from_string_literal(b"X").with_slice(1_usize, |__s| {
                (*__b0).splice(0_usize..__end, __s.iter().copied());
            });
        })
    };
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"Xbc").with_c_str(|__s| {
                (*chained.borrow())[..(*chained.borrow()).len().saturating_sub(1)] == *__s
            })) && (Ptr::<i8>::from_string_literal(b"A").with_c_str(|__s| {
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
            Ptr::<i8>::from_string_literal(b"!")
                .with_slice(1_usize, |__s| (*__b0).extend_from_slice(__s));
            (*__b0).push(0);
        })
    };
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"el!").with_c_str(|__s| {
                (*chained.borrow())[..(*chained.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    let self_: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"ab").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let self_ptr: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new((self_.as_pointer())));
    {
        let mut __tmp_8 = { { (*self_.borrow())[0_usize] } };
        self_.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + 2_usize, __tmp_8);
            (*__b0).push(0);
        })
    };
    {
        let mut __tmp_9 = { (index!((*self_ptr.borrow()), 1_usize).read()) };
        (*self_ptr.borrow()).with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + 1_usize, __tmp_9);
            (*__b0).push(0);
        })
    };
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"abaab").with_c_str(|__s| {
                (*self_.borrow())[..(*self_.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    {
        (*self_ptr.borrow()).with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + 1_usize, ('c' as i8));
            (*__b0).push(0);
        });
        (*self_ptr.borrow()).with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + 1_usize, ('d' as i8));
            (*__b0).push(0);
        })
    };
    let self_ref: Ptr<Vec<i8>> = self_.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).resize((*__b0).len() + 1_usize, ('e' as i8));
        (*__b0).push(0);
        self_.as_pointer()
    });
    self_ref.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).resize((*__b0).len() + 1_usize, ('f' as i8));
        (*__b0).push(0);
    });
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"abaabcdef").with_c_str(|__s| {
                (*self_.borrow())[..(*self_.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    let local: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"x").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    {
        {
            let mut __tmp_10 = { { (*local.borrow())[0_usize] } };
            local.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).resize((*__b0).len() + 1_usize, __tmp_10);
                (*__b0).push(0);
            })
        };
        local.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + 1_usize, ('y' as i8));
            (*__b0).push(0);
        })
    };
    {
        let mut __tmp_11 = { (*local.borrow()).clone() };
        (*local.borrow_mut()) = __tmp_11;
    };
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"xxy").with_c_str(|__s| {
                (*local.borrow())[..(*local.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    let mut t0: usize = ((*s1.borrow()).len() - 1);
    let mut t1: usize = (t0).wrapping_add(((p1.read()) as usize));
    let mut t2: usize = (t1).wrapping_add(((*s2.borrow()).len() - 1));
    let mut t3: usize = (t2).wrapping_add(((*s3.borrow()).len() - 1));
    let mut t4: usize = (t3).wrapping_add(((*s4.borrow()).len() - 1));
    assert!(({ ((t4).wrapping_add(((*s5.borrow()).len() - 1)) == 139_usize) }));
    assert!(match (Rc::new(RefCell::new(
        (-42_i32)
            .format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>()
    ))
    .as_pointer(),)
    {
        (__tmp_12,) => {
            Ptr::<i8>::from_string_literal(b"-42").with_c_str(|__s| {
                (*__tmp_12.upgrade().deref())
                    [..(*__tmp_12.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            })
        }
    });
    assert!(match (Rc::new(RefCell::new(
        (-9223372036854775807_i64 - 1_i64)
            .format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>()
    ))
    .as_pointer(),)
    {
        (__tmp_13,) => {
            Ptr::<i8>::from_string_literal(b"-9223372036854775808").with_c_str(|__s| {
                (*__tmp_13.upgrade().deref())
                    [..(*__tmp_13.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            })
        }
    });
    assert!(match (Rc::new(RefCell::new(
        (1_i64 << 40)
            .format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>()
    ))
    .as_pointer(),)
    {
        (__tmp_14,) => {
            Ptr::<i8>::from_string_literal(b"1099511627776").with_c_str(|__s| {
                (*__tmp_14.upgrade().deref())
                    [..(*__tmp_14.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            })
        }
    });
    assert!(match (Rc::new(RefCell::new(
        4294967295_u32
            .format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>()
    ))
    .as_pointer(),)
    {
        (__tmp_15,) => {
            Ptr::<i8>::from_string_literal(b"4294967295").with_c_str(|__s| {
                (*__tmp_15.upgrade().deref())
                    [..(*__tmp_15.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            })
        }
    });
    assert!(match (Rc::new(RefCell::new(
        18446744073709551615_u64
            .format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>()
    ))
    .as_pointer(),)
    {
        (__tmp_16,) => {
            Ptr::<i8>::from_string_literal(b"18446744073709551615").with_c_str(|__s| {
                (*__tmp_16.upgrade().deref())
                    [..(*__tmp_16.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            })
        }
    });
    assert!(match (Rc::new(RefCell::new(
        0_u64
            .format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>()
    ))
    .as_pointer(),)
    {
        (__tmp_17,) => {
            Ptr::<i8>::from_string_literal(b"0").with_c_str(|__s| {
                (*__tmp_17.upgrade().deref())
                    [..(*__tmp_17.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            })
        }
    });
    assert!(match (Rc::new(RefCell::new(
        libcc2rs::format_c(b"%f", &[VaArg::Double(1.5_f32 as f64)])
            .into_iter()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>()
    ))
    .as_pointer(),)
    {
        (__tmp_18,) => {
            Ptr::<i8>::from_string_literal(b"1.500000").with_c_str(|__s| {
                (*__tmp_18.upgrade().deref())
                    [..(*__tmp_18.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            })
        }
    });
    assert!(match (Rc::new(RefCell::new(
        libcc2rs::format_c(b"%f", &[VaArg::Double(-0.25_f64 as f64)])
            .into_iter()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>()
    ))
    .as_pointer(),)
    {
        (__tmp_19,) => {
            Ptr::<i8>::from_string_literal(b"-0.250000").with_c_str(|__s| {
                (*__tmp_19.upgrade().deref())
                    [..(*__tmp_19.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            })
        }
    });
    let mut label: Vec<i8> = (t0 as u64)
        .format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as i8)
        .chain([0])
        .collect::<Vec<_>>();
    assert!(
        Ptr::<i8>::from_string_literal(b"5")
            .with_c_str(|__s| label[..label.len().saturating_sub(1)] == *__s)
    );
    let mut five: i32 = (t0 as i32);
    let mut bits: u32 = 4294967280_u32;
    assert!(
        (match (Rc::new(RefCell::new(
            (-five)
                .format_into(&mut std::fmt::NumBuffer::new())
                .bytes()
                .map(|__b| __b as i8)
                .chain([0])
                .collect::<Vec<_>>()
        ))
        .as_pointer(),)
        {
            (__tmp_20,) => {
                Ptr::<i8>::from_string_literal(b"-5").with_c_str(|__s| {
                    (*__tmp_20.upgrade().deref())
                        [..(*__tmp_20.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                })
            }
        }) && (match (Rc::new(RefCell::new(
            (!bits)
                .format_into(&mut std::fmt::NumBuffer::new())
                .bytes()
                .map(|__b| __b as i8)
                .chain([0])
                .collect::<Vec<_>>()
        ))
        .as_pointer(),)
        {
            (__tmp_21,) => {
                Ptr::<i8>::from_string_literal(b"15").with_c_str(|__s| {
                    (*__tmp_21.upgrade().deref())
                        [..(*__tmp_21.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                })
            }
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
