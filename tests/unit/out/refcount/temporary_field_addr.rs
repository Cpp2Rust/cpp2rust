#![feature(arbitrary_self_types)]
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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Inner {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
}
impl Inner {
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<Inner>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(self, values)),
            ((field_ptr!(_a0, values)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(self: Ptr<Self>) {
        Constructor::construct((field_ptr!(self, values)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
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
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(self, values)),
            ((field_ptr!(_a0, values)).bind_rvalue(),),
        );
        Inner::constructor_3(
            field_ptr!(self, inner),
            RvalueRef::bind(field_ptr!(_a0, inner)),
        );
        field!(self, name).write(Box::<[_]>::from(std::array::from_fn::<_, 8, _>(
            |__i: usize| (*_a0.upgrade().deref()).name[(__i) as usize],
        )));
    }
    pub fn constructor_1(self: Ptr<Self>) {
        Constructor::construct((field_ptr!(self, values)), ());
        Inner::constructor_1(field_ptr!(self, inner));
        field!(self, name).write((0..8).map(|_| 0_i8).collect::<Box<[i8]>>());
    }
}
pub fn make_0(__return: Ptr<Outer>, calls: LvalueRef<i32>) {
    let calls = calls.as_pointer();
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    {
        Constructor::construct(
            (field_ptr!(__return.clone(), values)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])))).decay()),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
        {
            Constructor::construct(
                (field_ptr!(field_ptr!(__return.clone(), inner), values)),
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6])))).decay()),
                    3,
                ))))
                .as_pointer())
                .bind_parameter_object(),),
            );
        };
        (field_ptr!(__return.clone(), name)).write(i8::array_from_literal(b"abc\0\0\0\0\0"));
    };
    return;
}
pub fn sum_1(values: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let values = values.as_pointer();
    let mut total: i32 = 0;
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin_const(
            ((values).clone()).bind_lvalue_const()
        )));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end_const(((values).clone()).bind_lvalue_const())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut value: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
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
        temporary!(__tmp_1: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            sum_1(LvalueRef::bind(
                (match temporary!(
                    __tmp_1,
                    ({ make_0(__tmp_1.as_pointer(), LvalueRef::bind(calls.as_pointer()),) })
                ) {
                    __tmp_0 => field_ptr!(__tmp_0, values),
                }),
            ))
        })
    };
    let mut nested: i32 = {
        temporary!(__tmp_3: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            sum_1(LvalueRef::bind(
                (match temporary!(
                    __tmp_3,
                    ({ make_0(__tmp_3.as_pointer(), LvalueRef::bind(calls.as_pointer()),) })
                ) {
                    __tmp_2 => field_ptr!(field_ptr!(__tmp_2, inner), values),
                }),
            ))
        })
    };
    let mut element: i32 = {
        temporary!(__tmp_5: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (CxxVector::at(
            (match temporary!(
                __tmp_5,
                ({ make_0(__tmp_5.as_pointer(), LvalueRef::bind(calls.as_pointer()),) })
            ) {
                __tmp_4 => field_ptr!(__tmp_4, values),
            })
            .bind_lvalue(),
            ({ (((*calls.borrow()) - 2) as usize) }),
        )
        .read())
    };
    let mut length: usize = {
        temporary!(__tmp_7: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match temporary!(
            __tmp_7,
            ({ make_0(__tmp_7.as_pointer(), LvalueRef::bind(calls.as_pointer()),) })
        ) {
            __tmp_6 => array_field_ptr!(__tmp_6, name),
        })
        .to_c_string_iterator()
        .count()
    };
    let mut aggregate: i32 = {
        temporary!(__tmp_9: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            sum_1(LvalueRef::bind(
                (match temporary!(__tmp_9, {
                    Constructor::construct(
                        (field_ptr!(__tmp_9.as_pointer(), values)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([7])))).decay()),
                            1,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                    {
                        Constructor::construct(
                            (field_ptr!(field_ptr!(__tmp_9.as_pointer(), inner), values)),
                            (((Rc::new(RefCell::new(CxxInitializerList::new(
                                ((Rc::new(RefCell::new(Box::<[_]>::from([8, 9])))).decay()),
                                2,
                            ))))
                            .as_pointer())
                            .bind_parameter_object(),),
                        );
                    };
                    (field_ptr!(__tmp_9.as_pointer(), name))
                        .write(i8::array_from_literal(b"x\0\0\0\0\0\0\0"));
                }) {
                    __tmp_8 => field_ptr!(field_ptr!(__tmp_8, inner), values),
                }),
            ))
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
