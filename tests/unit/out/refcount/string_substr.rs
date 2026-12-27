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
    let _dtor_s = DestroyGuard::new(&s);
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
            (__tmp_0, mut __tmp_1) => {
                let mut __tmp1 = (*__tmp_0.upgrade().deref())[(__tmp_1)
                    ..::std::cmp::min(
                        (__tmp_1) + (2_usize),
                        (*__tmp_0.upgrade().deref()).len().saturating_sub(1),
                    )]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            }
        },
    ));
    let _dtor_out = DestroyGuard::new(&out);
    printf!(b"receiver: %s %d\n", (out.decay()), (*calls.borrow()));
    (*calls.borrow_mut()) = 0;
    {
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*out.borrow_mut()) = (temporary!(
                __tmp_2 = Rc::new(RefCell::new(
                    match (temporary!(
                        __tmp_4,
                        ({
                            temporary_1(__tmp_4.as_pointer(), LvalueRef::bind(calls.as_pointer()))
                        })
                    ),)
                    {
                        (__tmp_3,) => {
                            {
                                let mut __tmp1 = (*__tmp_3.upgrade().deref())[(1_usize)
                                    ..::std::cmp::min(
                                        (1_usize) + (2_usize),
                                        (*__tmp_3.upgrade().deref()).len().saturating_sub(1),
                                    )]
                                    .to_vec();
                                __tmp1.push(0);
                                __tmp1
                            }
                        }
                    }
                ))
            ))
            .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
        }
    };
    printf!(b"temporary: %s %d\n", (out.decay()), (*calls.borrow()));
    {
        temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*out.borrow_mut()) = (temporary!(
                __tmp_5 = Rc::new(RefCell::new({
                    let mut __tmp_6 = {
                        ({
                            (*s.borrow_mut())[0_usize] = ('j' as i8);
                            0
                        } as usize)
                    };
                    let mut __tmp1 = (*s.borrow())[(__tmp_6)
                        ..::std::cmp::min(
                            (__tmp_6) + (2_usize),
                            (*s.borrow()).len().saturating_sub(1),
                        )]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                }))
            ))
            .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
        }
    };
    printf!(b"position mutation: %s %s\n", (out.decay()), (s.decay()));
    {
        temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*out.borrow_mut()) = (temporary!(
                __tmp_7 = Rc::new(RefCell::new({
                    let mut __tmp_8 = {
                        ({
                            (*s.borrow_mut())[1_usize] = ('a' as i8);
                            2
                        } as usize)
                    };
                    let mut __tmp1 = (*s.borrow())[(0_usize)
                        ..::std::cmp::min(
                            (0_usize) + (__tmp_8),
                            (*s.borrow()).len().saturating_sub(1),
                        )]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                }))
            ))
            .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
        }
    };
    printf!(b"count mutation: %s %s\n", (out.decay()), (s.decay()));
    (*out.borrow_mut())[0_usize] = ('X' as i8);
    (*s.borrow_mut())[1_usize] = ('b' as i8);
    printf!(b"independent: %s %s\n", (out.decay()), (s.decay()));
    let mut p: Ptr<Vec<i8>> = (s.as_pointer());
    {
        temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*out.borrow_mut()) = (temporary!(
                __tmp_9 = Rc::new(RefCell::new({
                    let mut __tmp1 = (*p.upgrade().deref())[(1_usize)
                        ..::std::cmp::min(
                            (1_usize) + (2_usize),
                            (*p.upgrade().deref()).len().saturating_sub(1),
                        )]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                }))
            ))
            .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
        }
    };
    printf!(b"pointer: %s\n", (out.decay()));
    {
        temporary!(__tmp_14: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*out.borrow_mut()) = (temporary!(
                __tmp_10 = Rc::new(RefCell::new(
                    match (temporary!(
                        __tmp_12 = Rc::new(RefCell::new(
                            match (temporary!(
                                __tmp_14 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            ),)
                            {
                                (__tmp_13,) => {
                                    {
                                        let mut __tmp1 = (*__tmp_13.upgrade().deref())[(1_usize)
                                            ..::std::cmp::min(
                                                (1_usize) + (3_usize),
                                                (*__tmp_13.upgrade().deref())
                                                    .len()
                                                    .saturating_sub(1),
                                            )]
                                            .to_vec();
                                        __tmp1.push(0);
                                        __tmp1
                                    }
                                }
                            }
                        ))
                    ),)
                    {
                        (__tmp_11,) => {
                            {
                                let mut __tmp1 = (*__tmp_11.upgrade().deref())[(1_usize)
                                    ..::std::cmp::min(
                                        (1_usize) + (1_usize),
                                        (*__tmp_11.upgrade().deref()).len().saturating_sub(1),
                                    )]
                                    .to_vec();
                                __tmp1.push(0);
                                __tmp1
                            }
                        }
                    }
                ))
            ))
            .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
        }
    };
    printf!(b"nested: %s\n", (out.decay()));
    {
        temporary!(__tmp_15: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*out.borrow_mut()) = (temporary!(
                __tmp_15 = Rc::new(RefCell::new({
                    let mut __tmp_16 = { ((*s.borrow()).len() - 1) };
                    let mut __tmp1 = (*s.borrow())[(__tmp_16)
                        ..::std::cmp::min(
                            (__tmp_16) + (0_usize),
                            (*s.borrow()).len().saturating_sub(1),
                        )]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                }))
            ))
            .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
        }
    };
    printf!(b"empty: %zu\n", ((*out.borrow()).len() - 1));
    let field: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_field = DestroyGuard::new(&field);
    let text: Value<Text> = Rc::new(RefCell::new(Text {
        value: field.as_pointer(),
    }));
    {
        temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*out.borrow_mut()) = (temporary!(
                __tmp_17 = Rc::new(RefCell::new({
                    let mut __tmp1 = (*{ (*text.borrow()).value.clone() }.upgrade().deref())
                        [(1_usize)
                            ..::std::cmp::min(
                                (1_usize) + (2_usize),
                                (*{ (*text.borrow()).value.clone() }.upgrade().deref())
                                    .len()
                                    .saturating_sub(1),
                            )]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                }))
            ))
            .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
        }
    };
    printf!(
        b"field: %s %s\n",
        (out.decay()),
        ({ (*text.borrow()).value.clone() }.decay())
    );
    object!(mut strings, (CxxVector<Vec<i8>>), |strings| {
        temporary!(__tmp_18: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (strings),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_18 = Rc::new(RefCell::new(Box::<[_]>::from([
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
        temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*out.borrow_mut()) = (temporary!(
                __tmp_19 = Rc::new(RefCell::new(
                    match ((strings).element((index.postfix_inc())),) {
                        (__tmp_20,) => {
                            {
                                let mut __tmp1 = (*__tmp_20.upgrade().deref())[(1_usize)
                                    ..::std::cmp::min(
                                        (1_usize) + (2_usize),
                                        (*__tmp_20.upgrade().deref()).len().saturating_sub(1),
                                    )]
                                    .to_vec();
                                __tmp1.push(0);
                                __tmp1
                            }
                        }
                    }
                ))
            ))
            .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
        }
    };
    printf!(b"element: %s %zu\n", (out.decay()), index);
    return 0;
}
pub fn __cpp2rust_init_globals() {}
