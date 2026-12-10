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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct Inner {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
}
impl Inner {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, values)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(56)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub inner: Inner,
    #[offset(48)]
    #[byte_size(8)]
    #[array_len(8)]
    pub name: Box<[i8]>,
}
impl Outer {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, values)));
        Inner::constructor_1(field_ptr!(this, inner));
        field!(this, name).write((0..8).map(|_| 0_i8).collect::<Box<[i8]>>());
    }
}
pub fn make_0(__return: Ptr<Outer>, calls: Ptr<i32>) {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
        temporary!(__tmp_3: Value<Box<[ i32 ]> > );
        temporary!(__tmp_2: Value<CxxInitializerList<i32> >);
        {
            Constructor::constructor(
                (field_ptr!(__return.clone(), values)),
                (({
                    temporary!(
                        __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                            {
                                temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1, 2, 3,]))));
                                __tmp_1.decay()
                            },
                            3
                        )))
                    );
                    __tmp_0.as_pointer()
                })
                .bind_parameter_object(),),
            );
            {
                Constructor::constructor(
                    (field_ptr!(field_ptr!(__return.clone(), inner), values)),
                    (({
                        temporary!(
                            __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                                {
                                    temporary!(
                                        __tmp_3 = Rc::new(RefCell::new(Box::new([4, 5, 6,])))
                                    );
                                    __tmp_3.decay()
                                },
                                3
                            )))
                        );
                        __tmp_2.as_pointer()
                    })
                    .bind_parameter_object(),),
                );
            };
            (field_ptr!(__return.clone(), name)).write(i8::array_from_literal(b"abc\0\0\0\0\0"));
        }
    };
    return;
}
pub fn sum_1(values: Ptr<CxxVector<i32>>) -> i32 {
    let mut total: i32 = 0;
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin_const(((values).clone()).bind_lvalue_const()),
            CxxVector::end_const(((values).clone()).bind_lvalue_const()),
        ) {
            let mut value: i32 =
                (Indirection::indirection(((__begin1).clone()).bind_lvalue_const())
                    .as_pointer()
                    .read());
            total += value;
        }
    }
    return total;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    let mut member: i32 = {
        temporary!(__tmp_5: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            sum_1(
                (match {
                    temporary!(
                        __tmp_5,
                        ({ make_0(__tmp_5.as_pointer(), calls.as_pointer(),) })
                    );
                    __tmp_5.as_pointer()
                } {
                    __tmp_4 => field_ptr!(__tmp_4, values),
                }),
            )
        })
    };
    let mut nested: i32 = {
        temporary!(__tmp_7: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            sum_1(
                (match {
                    temporary!(
                        __tmp_7,
                        ({ make_0(__tmp_7.as_pointer(), calls.as_pointer(),) })
                    );
                    __tmp_7.as_pointer()
                } {
                    __tmp_6 => field_ptr!(field_ptr!(__tmp_6, inner), values),
                }),
            )
        })
    };
    let mut element: i32 = {
        temporary!(__tmp_9: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (CxxVector::at(
            (match {
                temporary!(
                    __tmp_9,
                    ({ make_0(__tmp_9.as_pointer(), calls.as_pointer(),) })
                );
                __tmp_9.as_pointer()
            } {
                __tmp_8 => field_ptr!(__tmp_8, values),
            })
            .bind_lvalue(),
            ({ (((*calls.borrow()) - 2) as usize) }),
        )
        .read())
    };
    let mut length: usize = {
        temporary!(__tmp_11: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match {
            temporary!(
                __tmp_11,
                ({ make_0(__tmp_11.as_pointer(), calls.as_pointer(),) })
            );
            __tmp_11.as_pointer()
        } {
            __tmp_10 => array_field_ptr!(__tmp_10, name),
        })
        .to_c_string_iterator()
        .count()
    };
    let mut aggregate: i32 = {
        temporary!(__tmp_15: Value<Box<[ i32 ]> > );
        temporary!(__tmp_14: Value<CxxInitializerList<i32> >);
        temporary!(__tmp_17: Value<Box<[ i32 ]> > );
        temporary!(__tmp_16: Value<CxxInitializerList<i32> >);
        temporary!(__tmp_13: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            sum_1(
                (match {
                    temporary!(__tmp_13, {
                        Constructor::constructor(
                            (field_ptr!(__tmp_13.as_pointer(), values)),
                            (({
                                temporary!(
                                    __tmp_14 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        {
                                            temporary!(
                                                __tmp_15 = Rc::new(RefCell::new(Box::new([7,])))
                                            );
                                            __tmp_15.decay()
                                        },
                                        1
                                    )))
                                );
                                __tmp_14.as_pointer()
                            })
                            .bind_parameter_object(),),
                        );
                        {
                            Constructor::constructor(
                                (field_ptr!(field_ptr!(__tmp_13.as_pointer(), inner), values)),
                                (({
                                    temporary!(
                                        __tmp_16 = Rc::new(RefCell::new(CxxInitializerList::new(
                                            {
                                                temporary!(
                                                    __tmp_17 =
                                                        Rc::new(RefCell::new(Box::new([8, 9,])))
                                                );
                                                __tmp_17.decay()
                                            },
                                            2
                                        )))
                                    );
                                    __tmp_16.as_pointer()
                                })
                                .bind_parameter_object(),),
                            );
                        };
                        (field_ptr!(__tmp_13.as_pointer(), name))
                            .write(i8::array_from_literal(b"x\0\0\0\0\0\0\0"));
                    });
                    __tmp_13.as_pointer()
                } {
                    __tmp_12 => field_ptr!(field_ptr!(__tmp_12, inner), values),
                }),
            )
        })
    };
    printf!(
        b"%d %d %d %zu %d %d\n",
        member,
        nested,
        element,
        length,
        aggregate,
        (*calls.borrow())
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
