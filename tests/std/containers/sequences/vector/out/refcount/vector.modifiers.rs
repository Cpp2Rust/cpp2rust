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
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p2_push_back_nothrow_move_Element >>)]
#[constructor(constructor_3, RvalueRef<p2_push_back_nothrow_move_Element >)]
#[byte_size(12)]
pub struct p2_push_back_nothrow_move_Element {
    #[offset(0)]
    pub value: i32,
    #[offset(4)]
    pub moves: i32,
    #[offset(8)]
    pub copies: i32,
}
impl p2_push_back_nothrow_move_Element {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        field!(this, moves).write(0);
        field!(this, copies).write(0);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p2_push_back_nothrow_move_Element>>,
    ) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, moves).write(other.with(|__s| __s.moves));
        field!(this, copies).write((other.with(|__s| __s.copies) + 1));
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<p2_push_back_nothrow_move_Element>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, moves).write((other.with(|__s| __s.moves) + 1));
        field!(this, copies).write(other.with(|__s| __s.copies));
    }
}
pub fn test_0() {
    object!(v, (CxxVector<p2_push_back_nothrow_move_Element>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    {
        let __tmp_1: Value<p2_push_back_nothrow_move_Element> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            p2_push_back_nothrow_move_Element::constructor_1(__tmp_1.as_pointer(), 1);
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                ((__tmp_0).clone()).bind_rvalue(),
            ),
        }
    };
    {
        let __tmp_3: Value<p2_push_back_nothrow_move_Element> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            p2_push_back_nothrow_move_Element::constructor_1(__tmp_3.as_pointer(), 2);
            __tmp_3.as_pointer()
        },)
        {
            (__tmp_2,) => CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                ((__tmp_2).clone()).bind_rvalue(),
            ),
        }
    };
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.value) == 1)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.moves)
                == 2))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.copies)
                == 0)
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.value) == 2)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.moves)
                == 1))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.copies)
                == 0)
    );
}
#[derive(TypeTraits, CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p2_push_back_throwing_move_copyable_Element >>)]
#[constructor(constructor_3, RvalueRef<p2_push_back_throwing_move_copyable_Element >)]
#[byte_size(12)]
pub struct p2_push_back_throwing_move_copyable_Element {
    #[offset(0)]
    pub value: i32,
    #[offset(4)]
    pub moves: i32,
    #[offset(8)]
    pub copies: i32,
}
impl p2_push_back_throwing_move_copyable_Element {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        field!(this, moves).write(0);
        field!(this, copies).write(0);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p2_push_back_throwing_move_copyable_Element>>,
    ) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, moves).write(other.with(|__s| __s.moves));
        field!(this, copies).write((other.with(|__s| __s.copies) + 1));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<p2_push_back_throwing_move_copyable_Element>,
    ) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, moves).write((other.with(|__s| __s.moves) + 1));
        field!(this, copies).write(other.with(|__s| __s.copies));
    }
}
pub fn test_1() {
    object!(
        v,
        (CxxVector<p2_push_back_throwing_move_copyable_Element>),
        |v| DefaultConstructible::default_constructor((v.clone()))
    );
    {
        let __tmp_5: Value<p2_push_back_throwing_move_copyable_Element> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            p2_push_back_throwing_move_copyable_Element::constructor_1(__tmp_5.as_pointer(), 1);
            __tmp_5.as_pointer()
        },)
        {
            (__tmp_4,) => CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                ((__tmp_4).clone()).bind_rvalue(),
            ),
        }
    };
    {
        let __tmp_7: Value<p2_push_back_throwing_move_copyable_Element> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            p2_push_back_throwing_move_copyable_Element::constructor_1(__tmp_7.as_pointer(), 2);
            __tmp_7.as_pointer()
        },)
        {
            (__tmp_6,) => CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                ((__tmp_6).clone()).bind_rvalue(),
            ),
        }
    };
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.value) == 1)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.moves)
                == 1))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.copies)
                == 1)
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.value) == 2)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.moves)
                == 1))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.copies)
                == 0)
    );
}
#[derive(TypeTraits, CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRef<p2_push_back_throwing_move_not_copyable_Element >)]
#[byte_size(8)]
pub struct p2_push_back_throwing_move_not_copyable_Element {
    #[offset(0)]
    pub value: i32,
    #[offset(4)]
    pub moves: i32,
}
impl p2_push_back_throwing_move_not_copyable_Element {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        field!(this, moves).write(0);
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<p2_push_back_throwing_move_not_copyable_Element>,
    ) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, moves).write((other.with(|__s| __s.moves) + 1));
    }
}
pub fn test_2() {
    object!(
        v,
        (CxxVector<p2_push_back_throwing_move_not_copyable_Element>),
        |v| DefaultConstructible::default_constructor((v.clone()))
    );
    {
        let __tmp_9: Value<p2_push_back_throwing_move_not_copyable_Element> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            p2_push_back_throwing_move_not_copyable_Element::constructor_1(__tmp_9.as_pointer(), 1);
            __tmp_9.as_pointer()
        },)
        {
            (__tmp_8,) => CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                ((__tmp_8).clone()).bind_rvalue(),
            ),
        }
    };
    {
        let __tmp_11: Value<p2_push_back_throwing_move_not_copyable_Element> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            p2_push_back_throwing_move_not_copyable_Element::constructor_1(
                __tmp_11.as_pointer(),
                2,
            );
            __tmp_11.as_pointer()
        },)
        {
            (__tmp_10,) => CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                ((__tmp_10).clone()).bind_rvalue(),
            ),
        }
    };
    assert!(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.value) == 1)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.moves)
                == 2)
    );
    assert!(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.value) == 2)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.moves)
                == 1)
    );
}
#[derive(TypeTraits, CppRecord, Destructible, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<p2_push_back_vector_of_vectors_Element >>)]
#[constructor(constructor_3, RvalueRef<p2_push_back_vector_of_vectors_Element >)]
#[byte_size(4)]
pub struct p2_push_back_vector_of_vectors_Element {
    #[offset(0)]
    pub copies: i32,
}
impl p2_push_back_vector_of_vectors_Element {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p2_push_back_vector_of_vectors_Element>>,
    ) {
        let other = other.as_pointer();
        field!(this, copies).write((other.with(|__s| __s.copies) + 1));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<p2_push_back_vector_of_vectors_Element>,
    ) {
        let other = other.as_pointer();
        field!(this, copies).write(other.with(|__s| __s.copies));
    }
}
impl Default for p2_push_back_vector_of_vectors_Element {
    fn default() -> Self {
        { p2_push_back_vector_of_vectors_Element { copies: 0 } }
    }
}
pub fn test_3() {
    object!(
        inner,
        (CxxVector<p2_push_back_vector_of_vectors_Element>),
        |inner| Constructor::constructor((inner.clone()), (1_usize,))
    );
    object!(
        v,
        (CxxVector<CxxVector<p2_push_back_vector_of_vectors_Element>>),
        |v| DefaultConstructible::default_constructor((v.clone()))
    );
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (inner.as_pointer()).bind_lvalue_const(),
    );
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (inner.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        (CxxVector::element(
            (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
            0_usize
        )
        .with(|__s| __s.copies)
            == 1)
    );
    assert!(
        (CxxVector::element(
            (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
            0_usize
        )
        .with(|__s| __s.copies)
            == 1)
    );
}
thread_local!(
    pub static destructions_4: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static assignments_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    TypeTraits,
    CppRecord,
    DefaultConstructible,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Constructors,
)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p5_erase_range_counts_Element >>)]
#[byte_size(4)]
pub struct p5_erase_range_counts_Element {
    #[offset(0)]
    pub value: i32,
}
impl p5_erase_range_counts_Element {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<p5_erase_range_counts_Element>>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
    }
}
impl CopyAssignable for p5_erase_range_counts_Element {
    fn copy_assign(
        this: Ptr<Self>,
        other: LvalueRef<Const<p5_erase_range_counts_Element>>,
    ) -> Ptr<p5_erase_range_counts_Element> {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        (*assignments_5.with(Value::clone).borrow_mut()).prefix_inc();
        return (this).clone();
    }
}
impl Destructible for p5_erase_range_counts_Element {
    fn destroy(this: Ptr<Self>) {
        (*destructions_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn test_6() {
    object!(v, (CxxVector<p5_erase_range_counts_Element>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), 5_usize);
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5) {
            'for_body: {
                {
                    let __tmp_13: Value<p5_erase_range_counts_Element> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    match ({
                        p5_erase_range_counts_Element::constructor_1(__tmp_13.as_pointer(), i);
                        __tmp_13.as_pointer()
                    },)
                    {
                        (__tmp_12,) => CxxVector::push_back_rvalue(
                            (v.as_pointer()).bind_lvalue(),
                            ((__tmp_12).clone()).bind_rvalue(),
                        ),
                    }
                };
            }
            i.prefix_inc();
        }
    }
    destructions_4.with(|rc| *rc.borrow_mut() = 0);
    assignments_5.with(|rc| *rc.borrow_mut() = 0);
    {
        let __tmp_14: Value<RandomAccessIterator<p5_erase_range_counts_Element>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_15: Value<RandomAccessIterator<p5_erase_range_counts_Element>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        CxxVector::erase_range(
            (v.as_pointer()).bind_lvalue(),
            {
                let __v: Value<RandomAccessIterator<p5_erase_range_counts_Element>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                CopyConstructible::copy_constructor(
                    (__v.as_pointer()),
                    ({
                        {
                            let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                            Addition::addition(
                                (__tmp_14.as_pointer()),
                                (Rc::new(RefCell::new(CxxVector::begin(
                                    (v.as_pointer()).bind_lvalue(),
                                )))
                                .as_pointer())
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        };
                        __tmp_14.as_pointer()
                    })
                    .bind_lvalue_const(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<RandomAccessIterator<p5_erase_range_counts_Element>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                CopyConstructible::copy_constructor(
                    (__v.as_pointer()),
                    ({
                        {
                            let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
                            Addition::addition(
                                (__tmp_15.as_pointer()),
                                (Rc::new(RefCell::new(CxxVector::begin(
                                    (v.as_pointer()).bind_lvalue(),
                                )))
                                .as_pointer())
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        };
                        __tmp_15.as_pointer()
                    })
                    .bind_lvalue_const(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        )
    };
    assert!((destructions_4.with(|rc| *rc.borrow()) == 2));
    assert!((assignments_5.with(|rc| *rc.borrow()) == 2));
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)
                .with(|__s| __s.value)
                == 0))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.value)
                == 3))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.value)
                == 4)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_insert_input_iterators_linear_Input {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl p1_insert_input_iterators_linear_Input {
    pub fn operator_deref(this: Ptr<Self>) -> Ptr<i32> {
        return this.with(|__s| __s.p.clone());
    }
    pub fn operator_inc_2(this: Ptr<Self>) -> Ptr<p1_insert_input_iterators_linear_Input> {
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return (this).clone();
    }
    pub fn operator_post_inc_3(
        this: Ptr<Self>,
        mut _a0: i32,
    ) -> p1_insert_input_iterators_linear_Input {
        let mut old: p1_insert_input_iterators_linear_Input = (*this.upgrade().deref()).clone();
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return old;
    }
    pub fn operator_eq(
        this: Ptr<Self>,
        other: Ptr<p1_insert_input_iterators_linear_Input>,
    ) -> bool {
        return ({ this.with(|__s| __s.p.clone()) } == { other.with(|__s| __s.p.clone()) });
    }
    pub fn operator_ne(
        this: Ptr<Self>,
        other: Ptr<p1_insert_input_iterators_linear_Input>,
    ) -> bool {
        return ({ this.with(|__s| __s.p.clone()) } != { other.with(|__s| __s.p.clone()) });
    }
}
operators!(
    p1_insert_input_iterators_linear_Input,
    is_equal = |__lhs, __rhs| {
        ({ p1_insert_input_iterators_linear_Input::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ p1_insert_input_iterators_linear_Input::operator_ne((__lhs).clone(), (__rhs).clone()) })
    },
    indirection = |__lhs| -> LvalueRef<i32> {
        (LvalueRef::bind(
            ({ p1_insert_input_iterators_linear_Input::operator_deref((__lhs).clone()) }),
        ))
    },
    prefix_increment = |__lhs| -> LvalueRef<p1_insert_input_iterators_linear_Input> {
        (LvalueRef::bind(
            ({ p1_insert_input_iterators_linear_Input::operator_inc_2((__lhs).clone()) }),
        ))
    },
    postfix_increment = |__return, __lhs| -> p1_insert_input_iterators_linear_Input {
        __return.write(
            ({ p1_insert_input_iterators_linear_Input::operator_post_inc_3((__lhs).clone(), 0) }),
        );
    },
);
impl IteratorTraits for p1_insert_input_iterators_linear_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = Ptr<i32>;
    type IteratorCategory = InputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, DefaultInitializable, Swappable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p1_insert_input_iterators_linear_Element >>)]
#[constructor(constructor_3, RvalueRef<p1_insert_input_iterators_linear_Element >)]
#[byte_size(8)]
pub struct p1_insert_input_iterators_linear_Element {
    #[offset(0)]
    pub value: i32,
    #[offset(4)]
    pub moves: i32,
}
impl p1_insert_input_iterators_linear_Element {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        field!(this, moves).write(0);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p1_insert_input_iterators_linear_Element>>,
    ) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, moves).write(other.with(|__s| __s.moves));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<p1_insert_input_iterators_linear_Element>,
    ) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, moves).write((other.with(|__s| __s.moves) + 1));
    }
}
impl CopyAssignable for p1_insert_input_iterators_linear_Element {
    fn copy_assign(
        this: Ptr<Self>,
        other: LvalueRef<Const<p1_insert_input_iterators_linear_Element>>,
    ) -> Ptr<p1_insert_input_iterators_linear_Element> {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, moves).write(other.with(|__s| __s.moves));
        return (this).clone();
    }
}
impl MoveAssignable for p1_insert_input_iterators_linear_Element {
    fn move_assign(
        this: Ptr<Self>,
        other: RvalueRef<p1_insert_input_iterators_linear_Element>,
    ) -> Ptr<p1_insert_input_iterators_linear_Element> {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, moves).write((other.with(|__s| __s.moves) + 1));
        return (this).clone();
    }
}
pub fn max_tail_moves_7(mut first: Ptr<i32>, mut last: Ptr<i32>) -> i32 {
    object!(
        v,
        (CxxVector<p1_insert_input_iterators_linear_Element>),
        |v| DefaultConstructible::default_constructor((v.clone()))
    );
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), 32_usize);
    {
        let __tmp_17: Value<p1_insert_input_iterators_linear_Element> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            p1_insert_input_iterators_linear_Element::constructor_1(__tmp_17.as_pointer(), 0);
            __tmp_17.as_pointer()
        },)
        {
            (__tmp_16,) => CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                ((__tmp_16).clone()).bind_rvalue(),
            ),
        }
    };
    {
        let __tmp_19: Value<p1_insert_input_iterators_linear_Element> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            p1_insert_input_iterators_linear_Element::constructor_1(__tmp_19.as_pointer(), 1);
            __tmp_19.as_pointer()
        },)
        {
            (__tmp_18,) => CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                ((__tmp_18).clone()).bind_rvalue(),
            ),
        }
    };
    {
        let __tmp_21: Value<p1_insert_input_iterators_linear_Element> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            p1_insert_input_iterators_linear_Element::constructor_1(__tmp_21.as_pointer(), 2);
            __tmp_21.as_pointer()
        },)
        {
            (__tmp_20,) => CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                ((__tmp_20).clone()).bind_rvalue(),
            ),
        }
    };
    field!(
        CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize),
        moves
    )
    .write(0);
    field!(
        CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize),
        moves
    )
    .write(0);
    {
        let __tmp_22: Value<RandomAccessIterator<p1_insert_input_iterators_linear_Element>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        CxxVector::insert_iterators(
            (v.as_pointer()).bind_lvalue(),
            {
                let __v: Value<RandomAccessIterator<p1_insert_input_iterators_linear_Element>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                CopyConstructible::copy_constructor(
                    (__v.as_pointer()),
                    ({
                        {
                            let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                            Addition::addition(
                                (__tmp_22.as_pointer()),
                                (Rc::new(RefCell::new(CxxVector::begin(
                                    (v.as_pointer()).bind_lvalue(),
                                )))
                                .as_pointer())
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        };
                        __tmp_22.as_pointer()
                    })
                    .bind_lvalue_const(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            (p1_insert_input_iterators_linear_Input { p: (first).clone() }),
            (p1_insert_input_iterators_linear_Input { p: (last).clone() }),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                p1_insert_input_iterators_linear_Element::constructor_1(
                    __return.clone(),
                    (__arg0.read()),
                );
            },
        )
    };
    let mut n: usize = ((((last).clone() - (first).clone()) as i64) as usize);
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == (n).wrapping_add(3_usize)));
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.value) == 0)
            && ({
                CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.value)
            } == { (first.read()) }))
            && ({ CxxVector::element((v.as_pointer()).bind_lvalue(), n).with(|__s| __s.value) }
                == { ((last.offset(-((1) as isize))).read()) })
    );
    assert!(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), (n).wrapping_add(1_usize))
            .with(|__s| __s.value)
            == 1)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (n).wrapping_add(2_usize))
                .with(|__s| __s.value)
                == 2)
    );
    return if (CxxVector::element((v.as_pointer()).bind_lvalue(), (n).wrapping_add(1_usize))
        .with(|__s| __s.moves)
        > CxxVector::element((v.as_pointer()).bind_lvalue(), (n).wrapping_add(2_usize))
            .with(|__s| __s.moves))
    {
        CxxVector::element((v.as_pointer()).bind_lvalue(), (n).wrapping_add(1_usize))
            .with(|__s| __s.moves)
    } else {
        CxxVector::element((v.as_pointer()).bind_lvalue(), (n).wrapping_add(2_usize))
            .with(|__s| __s.moves)
    };
}
pub fn test_8() {
    let src: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 16) {
            'for_body: {
                (*src.borrow_mut())[(i) as usize] = (10 + i);
            }
            i.prefix_inc();
        }
    }
    assert!(
        (({ max_tail_moves_7(src.decay(), src.decay().offset((4) as isize),) })
            == ({ max_tail_moves_7(src.decay(), src.decay().offset((16) as isize),) }))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    ({ test_6() });
    ({ test_8() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = destructions_4.with(|_| ());
    let _ = assignments_5.with(|_| ());
}
