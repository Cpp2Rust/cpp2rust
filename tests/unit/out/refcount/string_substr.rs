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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Text {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<Vec<i8>>,
}
pub fn receiver_0(s: LvalueRef<Vec<i8>>, calls: LvalueRef<i32>) -> LvalueRef<Vec<i8>> {
    let s = s.as_pointer();
    let calls = calls.as_pointer();
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    return LvalueRef::bind((s).clone());
}
pub fn temporary_1(__return: Ptr<Vec<i8>>, calls: LvalueRef<i32>) {
    let calls = calls.as_pointer();
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    __return.write({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
        __bytes.push(0);
        __bytes
    });
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = std::mem::DropGuard::new(s.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    let out: Value<Vec<i8>> = Rc::new(RefCell::new(
        match (
            ({
                receiver_0(
                    LvalueRef::bind(s.as_pointer()),
                    LvalueRef::bind(calls.as_pointer()),
                )
            })
            .as_pointer(),
            { ((*calls.borrow()) as usize) },
        ) {
            (__tmp_0, mut __tmp_1) => (__tmp_0).with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s[(__tmp_1)
                    ..::std::cmp::min((__tmp_1) + (2_usize), __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            }),
        },
    ));
    let _dtor_out = std::mem::DropGuard::new(out.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    printf!(b"receiver: %s %d\n", (out.decay()), (*calls.borrow()));
    (*calls.borrow_mut()) = 0;
    {
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (out.as_pointer()).write(
                ((temporary!(
                    __tmp_2,
                    ({ temporary_1(__tmp_2.as_pointer(), LvalueRef::bind(calls.as_pointer()),) })
                ))
                .with(|__s: &Vec<i8>| {
                    let mut __tmp1 = __s[(1_usize)
                        ..::std::cmp::min((1_usize) + (2_usize), __s.len().saturating_sub(1))]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                })),
            );
            (out.as_pointer()).bind_lvalue()
        }
    };
    printf!(b"temporary: %s %d\n", (out.decay()), (*calls.borrow()));
    {
        (out.as_pointer()).write(
            ({
                let mut __tmp_3 = {
                    ({
                        (*s.borrow_mut())[0_usize] = ('j' as i8);
                        0
                    } as usize)
                };
                (s.as_pointer()).with(|__s: &Vec<i8>| {
                    let mut __tmp1 = __s[(__tmp_3)
                        ..::std::cmp::min((__tmp_3) + (2_usize), __s.len().saturating_sub(1))]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                })
            }),
        );
        (out.as_pointer()).bind_lvalue()
    };
    printf!(b"position mutation: %s %s\n", (out.decay()), (s.decay()));
    {
        (out.as_pointer()).write(
            ({
                let mut __tmp_4 = {
                    ({
                        (*s.borrow_mut())[1_usize] = ('a' as i8);
                        2
                    } as usize)
                };
                (s.as_pointer()).with(|__s: &Vec<i8>| {
                    let mut __tmp1 = __s[(0_usize)
                        ..::std::cmp::min((0_usize) + (__tmp_4), __s.len().saturating_sub(1))]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                })
            }),
        );
        (out.as_pointer()).bind_lvalue()
    };
    printf!(b"count mutation: %s %s\n", (out.decay()), (s.decay()));
    (*out.borrow_mut())[0_usize] = ('X' as i8);
    (*s.borrow_mut())[1_usize] = ('b' as i8);
    printf!(b"independent: %s %s\n", (out.decay()), (s.decay()));
    let mut p: Ptr<Vec<i8>> = (s.as_pointer());
    {
        (out.as_pointer()).write(
            ((p).with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s[(1_usize)
                    ..::std::cmp::min((1_usize) + (2_usize), __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            })),
        );
        (out.as_pointer()).bind_lvalue()
    };
    printf!(b"pointer: %s\n", (out.decay()));
    {
        temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (out.as_pointer()).write(
                ((temporary!(
                    __tmp_5 = Rc::new(RefCell::new(
                        (temporary!(
                            __tmp_6 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        ))
                        .with(|__s: &Vec<i8>| {
                            let mut __tmp1 = __s[(1_usize)
                                ..::std::cmp::min(
                                    (1_usize) + (3_usize),
                                    __s.len().saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        })
                    ))
                ))
                .with(|__s: &Vec<i8>| {
                    let mut __tmp1 = __s[(1_usize)
                        ..::std::cmp::min((1_usize) + (1_usize), __s.len().saturating_sub(1))]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                })),
            );
            (out.as_pointer()).bind_lvalue()
        }
    };
    printf!(b"nested: %s\n", (out.decay()));
    {
        (out.as_pointer()).write(
            ({
                let mut __tmp_7 = { ((*s.borrow()).len() - 1) };
                (s.as_pointer()).with(|__s: &Vec<i8>| {
                    let mut __tmp1 = __s[(__tmp_7)
                        ..::std::cmp::min((__tmp_7) + (0_usize), __s.len().saturating_sub(1))]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                })
            }),
        );
        (out.as_pointer()).bind_lvalue()
    };
    printf!(b"empty: %zu\n", ((*out.borrow()).len() - 1));
    let field: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_field = std::mem::DropGuard::new(field.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let text: Value<Text> = Rc::new(RefCell::new(Text {
        value: field.as_pointer(),
    }));
    {
        (out.as_pointer()).write(
            (({ (*text.borrow()).value.clone() }).with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s[(1_usize)
                    ..::std::cmp::min((1_usize) + (2_usize), __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            })),
        );
        (out.as_pointer()).bind_lvalue()
    };
    printf!(
        b"field: %s %s\n",
        (out.decay()),
        ({ (*text.borrow()).value.clone() }.decay())
    );
    object!(strings, (CxxVector<Vec<i8>>), |strings| {
        temporary!(__tmp_8: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Constructor::constructor(
            (strings.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_8 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"world")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    let mut index: usize = 0_usize;
    {
        (out.as_pointer()).write(
            (((CxxVector::element((strings.as_pointer()).bind_lvalue(), (index.postfix_inc()))
                .bind_lvalue())
            .as_pointer())
            .with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s[(1_usize)
                    ..::std::cmp::min((1_usize) + (2_usize), __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            })),
        );
        (out.as_pointer()).bind_lvalue()
    };
    printf!(b"element: %s %zu\n", (out.decay()), index);
    return 0;
}
pub fn __cpp2rust_init_globals() {}
