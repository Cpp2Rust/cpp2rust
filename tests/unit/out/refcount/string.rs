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
    __return.write({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"hello")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    });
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
    let empty: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_empty =
        std::mem::DropGuard::new(empty.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(({ (((*empty.borrow()).len() - 1) == 0_usize) }));
    let s1: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"hello")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s1 =
        std::mem::DropGuard::new(s1.clone(), |__p| Destructible::destroy(__p.as_pointer()));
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
                .decay()
                .cast_mut()
                .with_c_str(|__s| (*s1.borrow())[..(*s1.borrow()).len().saturating_sub(1)] == *__s)
        })
    );
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"world")
                .decay()
                .cast_mut()
                .with_c_str(|__s| (*s1.borrow())[..(*s1.borrow()).len().saturating_sub(1)] != *__s)
        })
    );
    assert!(
        ({
            !(Ptr::<i8>::from_string_literal(b"hello")
                .decay()
                .cast_mut()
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
    let _dtor_s2 =
        std::mem::DropGuard::new(s2.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    let mut p2: Ptr<i8> = s2.decay();
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((*s2.borrow()).len() - 1)) {
            'for_body: {
                assert!(
                    (((elem!(p2, i).read()) as i32) == (('a' as i8) as i32))
                        && (({ (*s2.borrow())[(i as usize)] } as i32) == (('a' as i8) as i32))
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
                    (((elem!(p2, i).read()) as i32) == (('a' as i8) as i32))
                        && (({ (*s2.borrow())[(i as usize)] } as i32) == (('a' as i8) as i32))
                );
            }
            i.prefix_inc();
        }
    }
    let s3: Value<Vec<i8>> = Rc::new(RefCell::new(s2.as_pointer().with(|__s: &Vec<i8>| {
        let mut __tmp1 =
            __s[2_usize..::std::cmp::min(2_usize + 5_usize, __s.len().saturating_sub(1))].to_vec();
        __tmp1.push(0);
        __tmp1
    })));
    let _dtor_s3 =
        std::mem::DropGuard::new(s3.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(({ (((*s3.borrow()).len() - 1) == 5_usize) }));
    assert!(({ (((*s3.borrow()).len() - 1) == ((*s3.borrow()).len() - 1)) }));
    let mut p3: Ptr<i8> = s3.decay();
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
    let s4: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __tmp_0 = {
            Ptr::<i8>::from_string_literal(b"l")
                .decay()
                .cast_mut()
                .with_c_str(|__lookup| {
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
    let _dtor_s4 =
        std::mem::DropGuard::new(s4.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(({ (((*s4.borrow()).len() - 1) == 3_usize) }));
    assert!(({ (((*s4.borrow()).len() - 1) == ((*s4.borrow()).len() - 1)) }));
    let mut p4: Ptr<i8> = s4.decay();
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
    let s5: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut r = ({ (*s1.borrow()).clone() });
        r.pop();
        Ptr::<i8>::from_string_literal(b", world")
            .decay()
            .cast_mut()
            .with_c_str(|__s| r.extend_from_slice(__s));
        r.push(0);
        r
    }));
    let _dtor_s5 =
        std::mem::DropGuard::new(s5.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(({ (((*s5.borrow()).len() - 1) == 12_usize) }));
    assert!(({ (((*s5.borrow()).len() - 1) == ((*s5.borrow()).len() - 1)) }));
    let mut p5: Ptr<i8> = s5.decay();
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
    let string: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __v = Vec::with_capacity(3_usize + 1);
        arr.decay()
            .with_slice(3_usize, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    }));
    let _dtor_string = std::mem::DropGuard::new(string.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    assert!(({ (((*string.borrow()).len() - 1) == 3_usize) }));
    assert!((({ (*string.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*string.borrow())[1_usize] } as i32) == (('a' as i8) as i32)));
    assert!((({ (*string.borrow())[2_usize] } as i32) == (('r' as i8) as i32)));
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"bar")
                .decay()
                .cast_mut()
                .with_c_str(|__s| {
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
            Ptr::<i8>::from_string_literal(b"bar")
                .decay()
                .cast_mut()
                .with_c_str(|__s| {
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
    let result: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut r = ({ (*string.borrow()).clone() });
        r.pop();
        Ptr::<i8>::from_string_literal(b" foo")
            .decay()
            .cast_mut()
            .with_c_str(|__s| r.extend_from_slice(__s));
        r.push(0);
        r
    }));
    let _dtor_result = std::mem::DropGuard::new(result.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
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
    let substr_0: Value<Vec<i8>> =
        Rc::new(RefCell::new(result.as_pointer().with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [5_usize..::std::cmp::min(5_usize + 3_usize, __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })));
    let _dtor_substr_0 = std::mem::DropGuard::new(substr_0.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    assert!(({ (((*substr_0.borrow()).len() - 1) == 3_usize) }));
    assert!((({ (*substr_0.borrow())[0_usize] } as i32) == (('f' as i8) as i32)));
    assert!((({ (*substr_0.borrow())[1_usize] } as i32) == (('o' as i8) as i32)));
    assert!((({ (*substr_0.borrow())[2_usize] } as i32) == (('o' as i8) as i32)));
    let substr_1: Value<Vec<i8>> =
        Rc::new(RefCell::new(result.as_pointer().with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [0_usize..::std::cmp::min(0_usize + 5_usize, __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })));
    let _dtor_substr_1 = std::mem::DropGuard::new(substr_1.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    assert!(({ (((*substr_1.borrow()).len() - 1) == 5_usize) }));
    assert!((({ (*substr_1.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*substr_1.borrow())[1_usize] } as i32) == (('a' as i8) as i32)));
    assert!((({ (*substr_1.borrow())[2_usize] } as i32) == (('r' as i8) as i32)));
    assert!((({ (*substr_1.borrow())[3_usize] } as i32) == 0));
    assert!((({ (*substr_1.borrow())[4_usize] } as i32) == ((' ' as i8) as i32)));
    let substr_2: Value<Vec<i8>> =
        Rc::new(RefCell::new(result.as_pointer().with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [0_usize..::std::cmp::min(0_usize + 15_usize, __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })));
    let _dtor_substr_2 = std::mem::DropGuard::new(substr_2.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    assert!(({ (((*substr_2.borrow()).len() - 1) == 8_usize) }));
    assert!((({ (*substr_2.borrow())[0_usize] } as i32) == (('b' as i8) as i32)));
    assert!((({ (*substr_2.borrow())[1_usize] } as i32) == (('a' as i8) as i32)));
    assert!((({ (*substr_2.borrow())[2_usize] } as i32) == (('r' as i8) as i32)));
    assert!((({ (*substr_2.borrow())[3_usize] } as i32) == 0));
    assert!((({ (*substr_2.borrow())[4_usize] } as i32) == ((' ' as i8) as i32)));
    assert!((({ (*substr_2.borrow())[5_usize] } as i32) == (('f' as i8) as i32)));
    assert!((({ (*substr_2.borrow())[6_usize] } as i32) == (('o' as i8) as i32)));
    assert!((({ (*substr_2.borrow())[7_usize] } as i32) == (('o' as i8) as i32)));
    let mut pos: usize = Ptr::<i8>::from_string_literal(b"b")
        .decay()
        .cast_mut()
        .with_c_str(|__lookup| {
            (*result.borrow())
                .iter()
                .take((*result.borrow()).len().saturating_sub(1))
                .rposition(|&x| __lookup.contains(&x))
                .unwrap_or(usize::MAX)
        });
    assert!((pos == 0_usize));
    pos = Ptr::<i8>::from_string_literal(b"f")
        .decay()
        .cast_mut()
        .with_c_str(|__lookup| {
            (*result.borrow())
                .iter()
                .take((*result.borrow()).len().saturating_sub(1))
                .rposition(|&x| __lookup.contains(&x))
                .unwrap_or(usize::MAX)
        });
    assert!((pos == 5_usize));
    pos = Ptr::<i8>::from_string_literal(b"o")
        .decay()
        .cast_mut()
        .with_c_str(|__lookup| {
            (*result.borrow())
                .iter()
                .take((*result.borrow()).len().saturating_sub(1))
                .rposition(|&x| __lookup.contains(&x))
                .unwrap_or(usize::MAX)
        });
    assert!((pos == 7_usize));
    pos = Ptr::<i8>::from_string_literal(b"x")
        .decay()
        .cast_mut()
        .with_c_str(|__lookup| {
            (*result.borrow())
                .iter()
                .take((*result.borrow()).len().saturating_sub(1))
                .rposition(|&x| __lookup.contains(&x))
                .unwrap_or(usize::MAX)
        });
    assert!((pos == ((-1_i64 as u64) as usize)));
    let bytes: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"a\xe9")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_bytes =
        std::mem::DropGuard::new(bytes.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"\xe9")
                .decay()
                .cast_mut()
                .with_c_str(|__lookup| {
                    (*bytes.borrow())
                        .iter()
                        .take((*bytes.borrow()).len().saturating_sub(1))
                        .rposition(|&x| __lookup.contains(&x))
                        .unwrap_or(usize::MAX)
                })
                == 1_usize)
        })
    );
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"\xc3")
                .decay()
                .cast_mut()
                .with_c_str(|__lookup| {
                    (*bytes.borrow())
                        .iter()
                        .take((*bytes.borrow()).len().saturating_sub(1))
                        .rposition(|&x| __lookup.contains(&x))
                        .unwrap_or(usize::MAX)
                })
                == ((-1_i64 as u64) as usize))
        })
    );
    pos = {
        let __hay = &(*result.borrow())[..(*result.borrow()).len().saturating_sub(1)];
        Ptr::<i8>::from_string_literal(b"f")
            .decay()
            .cast_mut()
            .with_c_str(|__needle| {
                (0_usize..=__hay.len().saturating_sub(__needle.len()))
                    .find(|&__i| __hay[__i..].starts_with(__needle))
                    .unwrap_or(usize::MAX)
            })
    };
    assert!((pos == 5_usize));
    pos = {
        let __hay = &(*result.borrow())[..(*result.borrow()).len().saturating_sub(1)];
        Ptr::<i8>::from_string_literal(b"oo")
            .decay()
            .cast_mut()
            .with_c_str(|__needle| {
                (0_usize..=__hay.len().saturating_sub(__needle.len()))
                    .find(|&__i| __hay[__i..].starts_with(__needle))
                    .unwrap_or(usize::MAX)
            })
    };
    assert!((pos == 6_usize));
    pos = {
        let __hay = &(*result.borrow())[..(*result.borrow()).len().saturating_sub(1)];
        Ptr::<i8>::from_string_literal(b"x")
            .decay()
            .cast_mut()
            .with_c_str(|__needle| {
                (0_usize..=__hay.len().saturating_sub(__needle.len()))
                    .find(|&__i| __hay[__i..].starts_with(__needle))
                    .unwrap_or(usize::MAX)
            })
    };
    assert!((pos == ((-1_i64 as u64) as usize)));
    let string_to_cast: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"cast")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_string_to_cast = std::mem::DropGuard::new(string_to_cast.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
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
    let once: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __tmp_1 = { substr_pos.postfix_inc() };
        s1.as_pointer().with(|__s: &Vec<i8>| {
            let mut __tmp1 = __s
                [__tmp_1..::std::cmp::min(__tmp_1 + 2_usize, __s.len().saturating_sub(1))]
                .to_vec();
            __tmp1.push(0);
            __tmp1
        })
    }));
    let _dtor_once =
        std::mem::DropGuard::new(once.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    printf!(b"position: %s %zu\n", once.decay(), substr_pos);
    let mut substr_count: usize = 2_usize;
    {
        (*once.borrow_mut()) = {
            let mut __tmp_2 = { substr_count.postfix_inc() };
            s1.as_pointer().with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s
                    [1_usize..::std::cmp::min(1_usize + __tmp_2, __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            })
        };
    };
    printf!(b"count: %s %zu\n", once.decay(), substr_count);
    let receiver_calls: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*once.borrow_mut()) = temporary!(
                __tmp_3,
                ({
                    counted_string_0(
                        __tmp_3.as_pointer(),
                        LvalueRef::bind(receiver_calls.as_pointer()),
                    )
                })
            )
            .with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s
                    [1_usize..::std::cmp::min(1_usize + 2_usize, __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            });
        }
    };
    printf!(
        b"receiver: %s %d\n",
        once.decay(),
        (*receiver_calls.borrow())
    );
    let ref_calls: Value<i32> = Rc::new(RefCell::new(0));
    let target: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"ab")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_target = std::mem::DropGuard::new(target.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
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
            if 0_usize >= (*__tmp_5.upgrade().deref()).len() - 1 {
                panic!("out of bounds access")
            }
            __tmp_5.decay().offset((0_usize) as isize)
        }
    }
    .write(('A' as i8));
    printf!(
        b"reference receiver: %s %d\n",
        target.decay(),
        (*ref_calls.borrow())
    );
    {
        temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"copy: %s\n",
            temporary!(__tmp_6 = Rc::new(RefCell::new((*target.borrow()).clone()))).decay()
        )
    };
    let targets: Value<Box<[Vec<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        {
            let mut __bytes = Ptr::<i8>::from_string_literal(b"cd")
                .decay()
                .cast_mut()
                .to_c_bytes();
            __bytes.push(0);
            __bytes
        },
        {
            let mut __bytes = Ptr::<i8>::from_string_literal(b"ef")
                .decay()
                .cast_mut()
                .to_c_bytes();
            __bytes.push(0);
            __bytes
        },
    ])));
    let _dtor_targets = std::mem::DropGuard::new(targets.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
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
        targets.decay().offset(0).decay(),
        targets.decay().offset(1).decay(),
        target_index
    );
    let chained: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_chained = std::mem::DropGuard::new(chained.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    {
        {
            ({
                let mut __tmp_8 = { (*target.borrow()).clone() };
                (*chained.borrow_mut()) = __tmp_8;
            });
            chained.with_mut(|__b0| {
                (*__b0).pop();
                Ptr::<i8>::from_string_literal(b"bc")
                    .decay()
                    .cast_mut()
                    .with_slice(2_usize, |__s| (*__b0).extend_from_slice(__s));
                (*__b0).push(0);
            })
        };
        chained.with_mut(|__b0| {
            let __end = std::cmp::min(0_usize + 1_usize, (*__b0).len().saturating_sub(1));
            Ptr::<i8>::from_string_literal(b"X")
                .decay()
                .cast_mut()
                .with_slice(1_usize, |__s| {
                    (*__b0).splice(0_usize..__end, __s.iter().copied());
                });
        })
    };
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"Xbc")
                .decay()
                .cast_mut()
                .with_c_str(|__s| {
                    (*chained.borrow())[..(*chained.borrow()).len().saturating_sub(1)] == *__s
                }))
                && (Ptr::<i8>::from_string_literal(b"A")
                    .decay()
                    .cast_mut()
                    .with_c_str(|__s| {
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
                .decay()
                .cast_mut()
                .with_slice(1_usize, |__s| (*__b0).extend_from_slice(__s));
            (*__b0).push(0);
        })
    };
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"el!")
                .decay()
                .cast_mut()
                .with_c_str(|__s| {
                    (*chained.borrow())[..(*chained.borrow()).len().saturating_sub(1)] == *__s
                })
        })
    );
    let self_: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"ab")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_self_ =
        std::mem::DropGuard::new(self_.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    let self_ptr: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new((self_.as_pointer())));
    {
        let mut __tmp_9 = { { (*self_.borrow())[0_usize] } };
        self_.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + 2_usize, __tmp_9);
            (*__b0).push(0);
        })
    };
    {
        let mut __tmp_10 = { (index!((*self_ptr.borrow()), 1_usize).read()) };
        (*self_ptr.borrow()).with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + 1_usize, __tmp_10);
            (*__b0).push(0);
        })
    };
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"abaab")
                .decay()
                .cast_mut()
                .with_c_str(|__s| {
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
            Ptr::<i8>::from_string_literal(b"abaabcdef")
                .decay()
                .cast_mut()
                .with_c_str(|__s| {
                    (*self_.borrow())[..(*self_.borrow()).len().saturating_sub(1)] == *__s
                })
        })
    );
    let local: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"x")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_local =
        std::mem::DropGuard::new(local.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        {
            let mut __tmp_11 = { { (*local.borrow())[0_usize] } };
            local.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).resize((*__b0).len() + 1_usize, __tmp_11);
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
        let mut __tmp_12 = { (*local.borrow()).clone() };
        (*local.borrow_mut()) = __tmp_12;
    };
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"xxy")
                .decay()
                .cast_mut()
                .with_c_str(|__s| {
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
    {
        temporary!(__tmp_14: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(match (temporary!(
            __tmp_14 = Rc::new(RefCell::new(
                (-42_i32)
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as i8)
                    .chain([0])
                    .collect::<Vec<_>>()
            ))
        ),)
        {
            (__tmp_13,) => {
                Ptr::<i8>::from_string_literal(b"-42")
                    .decay()
                    .cast_mut()
                    .with_c_str(|__s| {
                        (*__tmp_13.upgrade().deref())
                            [..(*__tmp_13.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
            }
        })
    };
    {
        temporary!(__tmp_16: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(match (temporary!(
            __tmp_16 = Rc::new(RefCell::new(
                (-9223372036854775807_i64 - 1_i64)
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as i8)
                    .chain([0])
                    .collect::<Vec<_>>()
            ))
        ),)
        {
            (__tmp_15,) => {
                Ptr::<i8>::from_string_literal(b"-9223372036854775808")
                    .decay()
                    .cast_mut()
                    .with_c_str(|__s| {
                        (*__tmp_15.upgrade().deref())
                            [..(*__tmp_15.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
            }
        })
    };
    {
        temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(match (temporary!(
            __tmp_18 = Rc::new(RefCell::new(
                (1_i64 << 40)
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as i8)
                    .chain([0])
                    .collect::<Vec<_>>()
            ))
        ),)
        {
            (__tmp_17,) => {
                Ptr::<i8>::from_string_literal(b"1099511627776")
                    .decay()
                    .cast_mut()
                    .with_c_str(|__s| {
                        (*__tmp_17.upgrade().deref())
                            [..(*__tmp_17.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
            }
        })
    };
    {
        temporary!(__tmp_20: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(match (temporary!(
            __tmp_20 = Rc::new(RefCell::new(
                4294967295_u32
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as i8)
                    .chain([0])
                    .collect::<Vec<_>>()
            ))
        ),)
        {
            (__tmp_19,) => {
                Ptr::<i8>::from_string_literal(b"4294967295")
                    .decay()
                    .cast_mut()
                    .with_c_str(|__s| {
                        (*__tmp_19.upgrade().deref())
                            [..(*__tmp_19.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
            }
        })
    };
    {
        temporary!(__tmp_22: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(match (temporary!(
            __tmp_22 = Rc::new(RefCell::new(
                18446744073709551615_u64
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as i8)
                    .chain([0])
                    .collect::<Vec<_>>()
            ))
        ),)
        {
            (__tmp_21,) => {
                Ptr::<i8>::from_string_literal(b"18446744073709551615")
                    .decay()
                    .cast_mut()
                    .with_c_str(|__s| {
                        (*__tmp_21.upgrade().deref())
                            [..(*__tmp_21.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
            }
        })
    };
    {
        temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(match (temporary!(
            __tmp_24 = Rc::new(RefCell::new(
                0_u64
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as i8)
                    .chain([0])
                    .collect::<Vec<_>>()
            ))
        ),)
        {
            (__tmp_23,) => {
                Ptr::<i8>::from_string_literal(b"0")
                    .decay()
                    .cast_mut()
                    .with_c_str(|__s| {
                        (*__tmp_23.upgrade().deref())
                            [..(*__tmp_23.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
            }
        })
    };
    {
        temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(match (temporary!(
            __tmp_26 = Rc::new(RefCell::new(
                libcc2rs::format_c(b"%f", &[VaArg::Double(1.5_f32 as f64)])
                    .into_iter()
                    .map(|__b| __b as i8)
                    .chain([0])
                    .collect::<Vec<_>>()
            ))
        ),)
        {
            (__tmp_25,) => {
                Ptr::<i8>::from_string_literal(b"1.500000")
                    .decay()
                    .cast_mut()
                    .with_c_str(|__s| {
                        (*__tmp_25.upgrade().deref())
                            [..(*__tmp_25.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
            }
        })
    };
    {
        temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(match (temporary!(
            __tmp_28 = Rc::new(RefCell::new(
                libcc2rs::format_c(b"%f", &[VaArg::Double(-0.25_f64 as f64)])
                    .into_iter()
                    .map(|__b| __b as i8)
                    .chain([0])
                    .collect::<Vec<_>>()
            ))
        ),)
        {
            (__tmp_27,) => {
                Ptr::<i8>::from_string_literal(b"-0.250000")
                    .decay()
                    .cast_mut()
                    .with_c_str(|__s| {
                        (*__tmp_27.upgrade().deref())
                            [..(*__tmp_27.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
            }
        })
    };
    let label: Value<Vec<i8>> = Rc::new(RefCell::new(
        (t0 as u64)
            .format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>(),
    ));
    let _dtor_label =
        std::mem::DropGuard::new(label.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"5")
                .decay()
                .cast_mut()
                .with_c_str(|__s| {
                    (*label.borrow())[..(*label.borrow()).len().saturating_sub(1)] == *__s
                })
        })
    );
    let mut five: i32 = (t0 as i32);
    let mut bits: u32 = 4294967280_u32;
    {
        temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_30 = Rc::new(RefCell::new(
                    (-five)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>()
                ))
            ),)
            {
                (__tmp_29,) => {
                    Ptr::<i8>::from_string_literal(b"-5")
                        .decay()
                        .cast_mut()
                        .with_c_str(|__s| {
                            (*__tmp_29.upgrade().deref())
                                [..(*__tmp_29.upgrade().deref()).len().saturating_sub(1)]
                                == *__s
                        })
                }
            }) && (match (temporary!(
                __tmp_32 = Rc::new(RefCell::new(
                    (!bits)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>()
                ))
            ),)
            {
                (__tmp_31,) => {
                    Ptr::<i8>::from_string_literal(b"15")
                        .decay()
                        .cast_mut()
                        .with_c_str(|__s| {
                            (*__tmp_31.upgrade().deref())
                                [..(*__tmp_31.upgrade().deref()).len().saturating_sub(1)]
                                == *__s
                        })
                }
            })
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
