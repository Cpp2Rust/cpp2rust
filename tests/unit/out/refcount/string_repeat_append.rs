extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn append_to_reference_0(s: LvalueRef<Vec<i8>>) {
    let s = s.as_pointer();
    {
        let __count: usize = (1_usize);
        let __c: i8 = ('r' as i8);
        (s).with_mut(|__v| {
            __v.pop();
            __v.resize(__v.len() + __count, __c);
            __v.push(0);
        });
        ((s).clone()).bind_lvalue()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let lengths: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_usize, 1_usize, 2_usize, 3_usize, 7_usize, 8_usize, 15_usize, 16_usize, 31_usize,
        64_usize,
    ])));
    let counts: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_usize, 1_usize, 2_usize, 3_usize, 8_usize, 33_usize,
    ])));
    let characters: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_i8,
        1_i8,
        2_i8,
        7_i8,
        9_i8,
        10_i8,
        13_i8,
        31_i8,
        32_i8,
        42_i8,
        65_i8,
        90_i8,
        97_i8,
        100_i8,
        127_i8,
        (-128_i32 as i8),
        (-127_i32 as i8),
        (-64_i32 as i8),
        (-2_i32 as i8),
        (-1_i32 as i8),
    ])));
    let mut initial: [i8; 5] = [
        ('a' as i8),
        0_i8,
        ('b' as i8),
        (-128_i32 as i8),
        (-1_i32 as i8),
    ];
    let mut cases: usize = 0_usize;
    {
        let __begin1: Value<Ptr<usize>> = Rc::new(RefCell::new(lengths.decay()));
        let __end1: Value<Ptr<usize>> =
            Rc::new(RefCell::new(lengths.decay().offset((10_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut length: usize = ((*__begin1.borrow()).read());
            {
                let __begin2: Value<Ptr<usize>> = Rc::new(RefCell::new(counts.decay()));
                let __end2: Value<Ptr<usize>> =
                    Rc::new(RefCell::new(counts.decay().offset((6_i64) as isize)));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let mut count: usize = ((*__begin2.borrow()).read());
                    {
                        let __begin3: Value<Ptr<i8>> = Rc::new(RefCell::new(characters.decay()));
                        let __end3: Value<Ptr<i8>> =
                            Rc::new(RefCell::new(characters.decay().offset((20_i64) as isize)));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let mut character: i8 = ((*__begin3.borrow()).read());
                            {
                                let mut shrink: i32 = 0;
                                'loop_: while (shrink < 2) {
                                    'for_body: {
                                        let s: Value<Vec<i8>> = Rc::new(RefCell::new(
                                            vec![('x' as i8); (length) as usize]
                                                .iter()
                                                .cloned()
                                                .chain(std::iter::once(0))
                                                .collect(),
                                        ));
                                        let _dtor_s = std::mem::DropGuard::new(s.clone(), |__p| {
                                            Destructible::destroy(ReferenceBinding::bind_lvalue(
                                                __p.as_pointer(),
                                            ))
                                        });
                                        {
                                            let mut i: usize = 0_usize;
                                            'loop_: while (i < length) {
                                                'for_body: {
                                                    (*s.borrow_mut())[i] = initial[((i)
                                                        .wrapping_rem(
                                                            (::std::mem::size_of::<[i8; 5]>()
                                                                as usize),
                                                        ))
                                                        as usize];
                                                }
                                                i.prefix_inc();
                                            }
                                        }
                                        if (shrink != 0) {
                                            (*s.borrow_mut()).shrink_to_fit();
                                        }
                                        {
                                            let __count: usize = (count);
                                            let __c: i8 = (character);
                                            (s.as_pointer()).with_mut(|__v| {
                                                __v.pop();
                                                __v.resize(__v.len() + __count, __c);
                                                __v.push(0);
                                            });
                                            (s.as_pointer()).bind_lvalue()
                                        };
                                        assert!(
                                            ({
                                                (((*s.borrow()).len() - 1)
                                                    == (length).wrapping_add(count))
                                            })
                                        );
                                        let mut data: Ptr<i8> = (s.decay());
                                        {
                                            let mut i: usize = 0_usize;
                                            'loop_: while (i < (length).wrapping_add(count)) {
                                                'for_body: {
                                                    assert!(
                                                        ({ ((elem!(data, i).read()) as i32) } == {
                                                            ((if (i < length) {
                                                                initial[((i).wrapping_rem(
                                                                    (::std::mem::size_of::<[i8; 5]>(
                                                                    )
                                                                        as usize),
                                                                ))
                                                                    as usize]
                                                            } else {
                                                                character
                                                            })
                                                                as i32)
                                                        })
                                                    );
                                                }
                                                i.prefix_inc();
                                            }
                                        }
                                        assert!(
                                            ({
                                                (((elem!(data, ((*s.borrow()).len() - 1)).read())
                                                    as i32)
                                                    == 0)
                                            })
                                        );
                                        cases.prefix_inc();
                                    }
                                    shrink.prefix_inc();
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let unboxed: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_unboxed = std::mem::DropGuard::new(unboxed.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        let __count: usize = (2_usize);
        let __c: i8 = ('b' as i8);
        (unboxed.as_pointer()).with_mut(|__v| {
            __v.pop();
            __v.resize(__v.len() + __count, __c);
            __v.push(0);
        });
        (unboxed.as_pointer()).bind_lvalue()
    };
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"abb")).with_c_str(|__s| {
                (*unboxed.borrow())[..(*unboxed.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    let indirect: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_indirect = std::mem::DropGuard::new(indirect.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({ append_to_reference_0(LvalueRef::bind(indirect.as_pointer())) });
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"cr")).with_c_str(|__s| {
                (*indirect.borrow())[..(*indirect.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    let mut pointer: Ptr<Vec<i8>> = (indirect.as_pointer());
    {
        let __count: usize = (0_usize);
        let __c: i8 = ('\0' as i8);
        (pointer).with_mut(|__v| {
            __v.pop();
            __v.resize(__v.len() + __count, __c);
            __v.push(0);
        });
        ((pointer).clone()).bind_lvalue()
    };
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"cr")).with_c_str(|__s| {
                (*indirect.borrow())[..(*indirect.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    let chained: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_chained = std::mem::DropGuard::new(chained.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    match (({
        let __count: usize = (3_usize);
        let __c: i8 = ('x' as i8);
        (chained.as_pointer()).with_mut(|__v| {
            __v.pop();
            __v.resize(__v.len() + __count, __c);
            __v.push(0);
        });
        (chained.as_pointer()).bind_lvalue()
    })
    .as_pointer(),)
    {
        (__tmp_0,) => {
            let __count: usize = (2_usize);
            let __c: i8 = ('y' as i8);
            (__tmp_0).with_mut(|__v| {
                __v.pop();
                __v.resize(__v.len() + __count, __c);
                __v.push(0);
            });
            ((__tmp_0).clone()).bind_lvalue()
        }
    };
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"axxxyy")).with_c_str(|__s| {
                (*chained.borrow())[..(*chained.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
    printf!(b"checked %zu appends\n", cases);
    return 0;
}
pub fn __cpp2rust_init_globals() {}
