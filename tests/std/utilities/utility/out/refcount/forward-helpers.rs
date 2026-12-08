extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let value: Value<i32> = Rc::new(RefCell::new(1));
    let mut forwarded: i32 = (*value.borrow());
    assert!((forwarded == 1));
    let lvalue: Ptr<i32> = value.as_pointer();
    lvalue.write(2);
    assert!(({ ((*value.borrow()) == 2) }));
}
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p6_forward_like_Movable >>)]
#[constructor(constructor_3, RvalueRef<p6_forward_like_Movable >)]
#[byte_size(4)]
pub struct p6_forward_like_Movable {
    #[offset(0)]
    pub value: i32,
}
impl p6_forward_like_Movable {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<p6_forward_like_Movable>>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<p6_forward_like_Movable>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
impl IsNothrowMoveConstructible for p6_forward_like_Movable {
    type Type = FalseType;
}
impl IsCopyConstructible for p6_forward_like_Movable {
    type Type = TrueType;
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_constructor, move_constructor)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct p6_forward_like_Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub member: p6_forward_like_Movable,
}
impl p6_forward_like_Holder {
    pub fn constructor_1(this: Ptr<Self>) {
        p6_forward_like_Movable::constructor_1(field_ptr!(this, member), 1);
    }
}
impl IsNothrowMoveConstructible for p6_forward_like_Holder {
    type Type = FalseType;
}
impl IsCopyConstructible for p6_forward_like_Holder {
    type Type = TrueType;
}
pub fn take_1(__return: Ptr<p6_forward_like_Movable>, self_: Ptr<p6_forward_like_Holder>) {
    p6_forward_like_Movable::constructor_2(
        __return.clone(),
        LvalueRef::bind(field_ptr!(self_, member)),
    );
    return;
}
pub fn take_2(__return: Ptr<p6_forward_like_Movable>, self_: Ptr<p6_forward_like_Holder>) {
    p6_forward_like_Movable::constructor_3(
        __return.clone(),
        RvalueRef::bind(field_ptr!(self_, member)),
    );
    return;
}
pub fn test_3() {
    object!(holder, p6_forward_like_Holder::constructor_1());
    object!(copied, p6_forward_like_Movable, |copied| ({
        take_1(copied.clone(), holder.as_pointer())
    }));
    assert!(({ (*copied.borrow()).value } == 1) && ({ (*holder.borrow()).member.value } == 1));
    object!(moved, p6_forward_like_Movable, |moved| ({
        take_2(moved.clone(), holder.as_pointer())
    }));
    assert!(({ (*moved.borrow()).value } == 1) && ({ (*holder.borrow()).member.value } == 0));
}
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, RvalueRef<p9_move_Movable >)]
#[byte_size(4)]
pub struct p9_move_Movable {
    #[offset(0)]
    pub value: i32,
}
impl p9_move_Movable {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(this: Ptr<Self>, other: RvalueRef<p9_move_Movable>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
impl IsNothrowMoveConstructible for p9_move_Movable {
    type Type = FalseType;
}
impl IsCopyConstructible for p9_move_Movable {
    type Type = FalseType;
}
pub fn test_4() {
    let mut number: i32 = 1;
    let mut moved: i32 = number;
    assert!((moved == 1) && (number == 1));
    let target: Value<i32> = Rc::new(RefCell::new(2));
    let mut pointer: Ptr<i32> = (target.as_pointer());
    let mut moved_pointer: Ptr<i32> = (pointer).clone();
    assert!(
        ({ (moved_pointer).clone() } == { (target.as_pointer()) })
            && ({ (pointer).clone() } == { (target.as_pointer()) })
    );
    object!(source, p9_move_Movable::constructor_1(3));
    object!(
        destination,
        p9_move_Movable::constructor_2(RvalueRef::bind(source.as_pointer()))
    );
    assert!(({ (*destination.borrow()).value } == 3) && ({ (*source.borrow()).value } == 0));
    object!(strings, CxxVector<Vec<i8>>, |strings| {
        DefaultConstructible::default_constructor((strings.clone()))
    });
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"text").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    CxxVector::push_back_rvalue(
        (strings.as_pointer()).bind_lvalue(),
        (text.as_pointer()).bind_rvalue(),
    );
    assert!(
        ({
            match (CxxVector::element(
                (strings.as_pointer()).bind_lvalue(),
                0_usize,
            ),)
            {
                (__tmp_0,) => Ptr::<i8>::from_string_literal(b"text").with_c_str(|__s| {
                    (*__tmp_0.upgrade().deref())
                        [..(*__tmp_0.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }
        })
    );
}
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p10_forward_in_template_A >>)]
#[constructor(constructor_3, RvalueRef<p10_forward_in_template_A >)]
#[byte_size(12)]
pub struct p10_forward_in_template_A {
    #[offset(0)]
    pub value: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl p10_forward_in_template_A {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<p10_forward_in_template_A>>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, copies).write((other.with(|__s| __s.copies) + 1));
        field!(this, moves).write(0);
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<p10_forward_in_template_A>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, copies).write(0);
        field!(this, moves).write((other.with(|__s| __s.moves) + 1));
        field!(other, value).write(0);
    }
}
impl IsNothrowMoveConstructible for p10_forward_in_template_A {
    type Type = FalseType;
}
impl IsCopyConstructible for p10_forward_in_template_A {
    type Type = TrueType;
}
pub fn make_5(__return: Ptr<p10_forward_in_template_A>, source: Ptr<p10_forward_in_template_A>) {
    p10_forward_in_template_A::constructor_2(__return.clone(), LvalueRef::bind((source).clone()));
    return;
}
pub fn make_6(__return: Ptr<p10_forward_in_template_A>, source: Ptr<p10_forward_in_template_A>) {
    p10_forward_in_template_A::constructor_3(__return.clone(), RvalueRef::bind((source).clone()));
    return;
}
pub fn test_7() {
    object!(a, p10_forward_in_template_A::constructor_1(1));
    object!(copied, p10_forward_in_template_A, |copied| ({
        make_5(copied.clone(), a.as_pointer())
    }));
    assert!(
        (({ (*copied.borrow()).value } == 1) && ({ (*copied.borrow()).copies } == 1))
            && ({ (*copied.borrow()).moves } == 0)
    );
    assert!(({ (*a.borrow()).value } == 1));
    object!(moved, p10_forward_in_template_A, |moved| ({
        make_6(moved.clone(), a.as_pointer())
    }));
    assert!(
        (({ (*moved.borrow()).value } == 1) && ({ (*moved.borrow()).copies } == 0))
            && ({ (*moved.borrow()).moves } == 1)
    );
    assert!(({ (*a.borrow()).value } == 0));
}
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p11_move_if_noexcept_NoexceptMove >>)]
#[constructor(constructor_3, RvalueRef<p11_move_if_noexcept_NoexceptMove >)]
#[byte_size(4)]
pub struct p11_move_if_noexcept_NoexceptMove {
    #[offset(0)]
    pub value: i32,
}
impl p11_move_if_noexcept_NoexceptMove {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p11_move_if_noexcept_NoexceptMove>>,
    ) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<p11_move_if_noexcept_NoexceptMove>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
impl IsNothrowMoveConstructible for p11_move_if_noexcept_NoexceptMove {
    type Type = TrueType;
}
impl IsCopyConstructible for p11_move_if_noexcept_NoexceptMove {
    type Type = TrueType;
}
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p11_move_if_noexcept_ThrowingMove >>)]
#[constructor(constructor_3, RvalueRef<p11_move_if_noexcept_ThrowingMove >)]
#[byte_size(4)]
pub struct p11_move_if_noexcept_ThrowingMove {
    #[offset(0)]
    pub value: i32,
}
impl p11_move_if_noexcept_ThrowingMove {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p11_move_if_noexcept_ThrowingMove>>,
    ) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<p11_move_if_noexcept_ThrowingMove>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
impl IsNothrowMoveConstructible for p11_move_if_noexcept_ThrowingMove {
    type Type = FalseType;
}
impl IsCopyConstructible for p11_move_if_noexcept_ThrowingMove {
    type Type = TrueType;
}
pub fn test_8() {
    object!(
        moved_from,
        p11_move_if_noexcept_NoexceptMove::constructor_1(1)
    );
    object!(
        moved,
        p11_move_if_noexcept_NoexceptMove::constructor_3(RvalueRef::bind(moved_from.as_pointer()))
    );
    assert!(({ (*moved.borrow()).value } == 1) && ({ (*moved_from.borrow()).value } == 0));
    object!(
        copied_from,
        p11_move_if_noexcept_ThrowingMove::constructor_1(2)
    );
    object!(
        copied,
        p11_move_if_noexcept_ThrowingMove::constructor_2(LvalueRef::bind(copied_from.as_pointer()))
    );
    assert!(({ (*copied.borrow()).value } == 2) && ({ (*copied_from.borrow()).value } == 2));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_3() });
    ({ test_4() });
    ({ test_7() });
    ({ test_8() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
