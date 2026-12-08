extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
impl IsNothrowMoveConstructible for p2_push_back_nothrow_move_Element {
    type Type = TrueType;
}
impl IsCopyConstructible for p2_push_back_nothrow_move_Element {
    type Type = TrueType;
}
pub fn test_0() {
    object!(v, CxxVector<p2_push_back_nothrow_move_Element>, |v| {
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
#[derive(CppRecord, DefaultInitializable, Constructors)]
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
impl IsNothrowMoveConstructible for p2_push_back_throwing_move_copyable_Element {
    type Type = FalseType;
}
impl IsCopyConstructible for p2_push_back_throwing_move_copyable_Element {
    type Type = TrueType;
}
pub fn test_1() {
    object!(
        v,
        CxxVector<p2_push_back_throwing_move_copyable_Element>,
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
#[derive(CppRecord, DefaultInitializable, Constructors)]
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
impl IsNothrowMoveConstructible for p2_push_back_throwing_move_not_copyable_Element {
    type Type = FalseType;
}
impl IsCopyConstructible for p2_push_back_throwing_move_not_copyable_Element {
    type Type = FalseType;
}
pub fn test_2() {
    object!(
        v,
        CxxVector<p2_push_back_throwing_move_not_copyable_Element>,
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
#[derive(CppRecord, Destructible, Constructors)]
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
impl IsNothrowMoveConstructible for p2_push_back_vector_of_vectors_Element {
    type Type = FalseType;
}
impl IsCopyConstructible for p2_push_back_vector_of_vectors_Element {
    type Type = TrueType;
}
pub fn test_3() {
    object!(
        inner,
        CxxVector<p2_push_back_vector_of_vectors_Element>,
        |inner| Constructor::constructor((inner.clone()), (1_usize,))
    );
    object!(
        v,
        CxxVector<CxxVector<p2_push_back_vector_of_vectors_Element>>,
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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
