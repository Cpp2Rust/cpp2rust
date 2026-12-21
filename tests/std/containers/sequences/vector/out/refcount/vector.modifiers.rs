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
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
        Constructor::construct((v.clone()), ())
    });
    {
        temporary!(__tmp_0: Value<p2_push_back_nothrow_move_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_0,
                p2_push_back_nothrow_move_Element::constructor_1(__tmp_0.as_pointer(), 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Value<p2_push_back_nothrow_move_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_1,
                p2_push_back_nothrow_move_Element::constructor_1(__tmp_1.as_pointer(), 2)
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.value)
            == 1)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.moves)
                == 2))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.copies)
                == 0))
    );
    assert!(
        ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.value)
            == 2)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.moves)
                == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.copies)
                == 0))
    );
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
        |v| Constructor::construct((v.clone()), ())
    );
    {
        temporary!(__tmp_2: Value<p2_push_back_throwing_move_copyable_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_2,
                p2_push_back_throwing_move_copyable_Element::constructor_1(__tmp_2.as_pointer(), 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_3: Value<p2_push_back_throwing_move_copyable_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_3,
                p2_push_back_throwing_move_copyable_Element::constructor_1(__tmp_3.as_pointer(), 2)
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.value)
            == 1)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.moves)
                == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.copies)
                == 1))
    );
    assert!(
        ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.value)
            == 2)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.moves)
                == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.copies)
                == 0))
    );
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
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
        |v| Constructor::construct((v.clone()), ())
    );
    {
        temporary!(__tmp_4: Value<p2_push_back_throwing_move_not_copyable_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_4,
                p2_push_back_throwing_move_not_copyable_Element::constructor_1(
                    __tmp_4.as_pointer(),
                    1
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_5: Value<p2_push_back_throwing_move_not_copyable_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_5,
                p2_push_back_throwing_move_not_copyable_Element::constructor_1(
                    __tmp_5.as_pointer(),
                    2
                )
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.value)
            == 1)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.moves)
                == 2))
    );
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.value)
            == 2)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.moves)
                == 1))
    );
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
        |inner| Constructor::construct((inner.clone()), ((1_usize),))
    );
    object!(
        v,
        (CxxVector<CxxVector<p2_push_back_vector_of_vectors_Element>>),
        |v| Constructor::construct((v.clone()), ())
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
        ((CxxVector::element(
            ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue(),
            (0_usize)
        ))
        .as_pointer()
        .with(|__s| __s.copies)
            == 1)
    );
    assert!(
        ((CxxVector::element(
            ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
                .bind_lvalue(),
            (0_usize)
        ))
        .as_pointer()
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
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
        this: LvalueRef<Self>,
        other: LvalueRef<Const<p5_erase_range_counts_Element>>,
    ) -> LvalueRef<p5_erase_range_counts_Element> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        (*assignments_5.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for p5_erase_range_counts_Element {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*destructions_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn test_6() {
    object!(v, (CxxVector<p5_erase_range_counts_Element>), |v| {
        Constructor::construct((v.clone()), ())
    });
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), (5_usize));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5) {
            'for_body: {
                {
                    temporary!(__tmp_6: Value<p5_erase_range_counts_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back_rvalue(
                        (v.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_6,
                            p5_erase_range_counts_Element::constructor_1(__tmp_6.as_pointer(), i)
                        ))
                        .bind_rvalue(),
                    )
                };
            }
            i.prefix_inc();
        }
    }
    destructions_4.with(|rc| *rc.borrow_mut() = 0);
    assignments_5.with(|rc| *rc.borrow_mut() = 0);
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<p5_erase_range_counts_Element> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<p5_erase_range_counts_Element> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<p5_erase_range_counts_Element> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<p5_erase_range_counts_Element> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<p5_erase_range_counts_Element> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<p5_erase_range_counts_Element> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<p5_erase_range_counts_Element>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::erase_range(
                (v.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_7,
                    Constructor::construct(
                        (__tmp_7.as_pointer()),
                        ((temporary!(__tmp_8, {
                            let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                            Addition::addition(
                                (__tmp_8.as_pointer()),
                                (temporary!(
                                    __tmp_9,
                                    (__tmp_9.as_pointer())
                                        .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_10,
                    Constructor::construct(
                        (__tmp_10.as_pointer()),
                        ((temporary!(__tmp_11, {
                            let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                            Addition::addition(
                                (__tmp_11.as_pointer()),
                                (temporary!(
                                    __tmp_12,
                                    (__tmp_12.as_pointer())
                                        .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    assert!((destructions_4.with(|rc| *rc.borrow()) == 2));
    assert!((assignments_5.with(|rc| *rc.borrow()) == 2));
    assert!(
        ((((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.value)
                == 0))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.value)
                == 3))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)))
                .as_pointer()
                .with(|__s| __s.value)
                == 4))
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
    return 0;
}
impl Constructor<(RvalueRef<Self>,)> for p2_push_back_nothrow_move_Element {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p2_push_back_nothrow_move_Element::constructor_3(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for p2_push_back_throwing_move_copyable_Element {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p2_push_back_throwing_move_copyable_Element::constructor_3(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p2_push_back_throwing_move_copyable_Element {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p2_push_back_throwing_move_copyable_Element::constructor_2(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for p2_push_back_throwing_move_not_copyable_Element {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p2_push_back_throwing_move_not_copyable_Element::constructor_3(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for p5_erase_range_counts_Element {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p5_erase_range_counts_Element::constructor_2(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p5_erase_range_counts_Element {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p5_erase_range_counts_Element::constructor_2(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<()> for p2_push_back_vector_of_vectors_Element {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p2_push_back_vector_of_vectors_Element {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p2_push_back_vector_of_vectors_Element::constructor_2(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for p2_push_back_vector_of_vectors_Element {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p2_push_back_vector_of_vectors_Element::constructor_3(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = destructions_4.with(|_| ());
    let _ = assignments_5.with(|_| ());
}
