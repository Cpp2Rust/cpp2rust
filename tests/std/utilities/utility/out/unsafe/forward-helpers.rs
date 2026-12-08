#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    let mut value: i32 = 1;
    let mut forwarded: i32 = value;
    assert!(((forwarded) == (1)));
    let lvalue: *mut i32 = &mut value;
    (*lvalue) = 2;
    assert!(((value) == (2)));
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p6_forward_like_Movable >>)]
#[constructor(constructor_3, RvalueRef<p6_forward_like_Movable >)]
pub struct p6_forward_like_Movable {
    pub value: i32,
}
impl p6_forward_like_Movable {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<p6_forward_like_Movable>>) {
        let other = (other.as_ptr() as *const p6_forward_like_Movable);
        (&raw mut (*this).value).write((*other).value);
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<p6_forward_like_Movable>) {
        let other = (other.as_ptr() as *mut p6_forward_like_Movable);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
impl IsNothrowMoveConstructible for p6_forward_like_Movable {
    type Type = FalseType;
}
impl IsCopyConstructible for p6_forward_like_Movable {
    type Type = TrueType;
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_constructor, move_constructor)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct p6_forward_like_Holder {
    pub member: p6_forward_like_Movable,
}
impl p6_forward_like_Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        p6_forward_like_Movable::constructor_1(&raw mut (*this).member, 1);
    }
}
impl IsNothrowMoveConstructible for p6_forward_like_Holder {
    type Type = FalseType;
}
impl IsCopyConstructible for p6_forward_like_Holder {
    type Type = TrueType;
}
pub unsafe fn take_1(__return: *mut p6_forward_like_Movable, self_: *mut p6_forward_like_Holder) {
    p6_forward_like_Movable::constructor_2(__return, LvalueRef::bind(&(*self_).member));
    return;
}
pub unsafe fn take_2(__return: *mut p6_forward_like_Movable, self_: *mut p6_forward_like_Holder) {
    p6_forward_like_Movable::constructor_3(__return, RvalueRef::bind(&mut (*self_).member));
    return;
}
pub unsafe fn test_3() {
    object!(holder, p6_forward_like_Holder::constructor_1());
    object!(copied, p6_forward_like_Movable, |copied| take_1(
        copied,
        &mut holder,
    ));
    assert!(((copied.value) == (1)) && ((holder.member.value) == (1)));
    object!(moved, p6_forward_like_Movable, |moved| take_2(
        moved,
        &mut holder,
    ));
    assert!(((moved.value) == (1)) && ((holder.member.value) == (0)));
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, RvalueRef<p9_move_Movable >)]
pub struct p9_move_Movable {
    pub value: i32,
}
impl p9_move_Movable {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: RvalueRef<p9_move_Movable>) {
        let other = (other.as_ptr() as *mut p9_move_Movable);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
impl IsNothrowMoveConstructible for p9_move_Movable {
    type Type = FalseType;
}
impl IsCopyConstructible for p9_move_Movable {
    type Type = FalseType;
}
pub unsafe fn test_4() {
    let mut number: i32 = 1;
    let mut moved: i32 = number;
    assert!(((moved) == (1)) && ((number) == (1)));
    let mut target: i32 = 2;
    let mut pointer: *mut i32 = (&mut target as *mut i32);
    let mut moved_pointer: *mut i32 = pointer;
    assert!(
        ((moved_pointer) == (&mut target as *mut i32)) && ((pointer) == (&mut target as *mut i32))
    );
    object!(source, p9_move_Movable::constructor_1(3));
    object!(
        destination,
        p9_move_Movable::constructor_2(RvalueRef::bind(&mut source))
    );
    assert!(((destination.value) == (3)) && ((source.value) == (0)));
    object!(strings, CxxVector<Vec<libc::c_char>>, |strings| {
        DefaultConstructible::default_constructor((strings))
    });
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"text".as_ptr(),
        (0..).take_while(|&i| *c"text".as_ptr().add(i) != 0).count() + 1,
    )
    .to_vec();
    CxxVector::push_back_rvalue((&mut strings).bind_lvalue(), (&mut text).bind_rvalue());
    assert!(
        (*CxxVector::element((&mut strings).bind_lvalue(), 0_usize)) == {
            std::slice::from_raw_parts(
                c"text".as_ptr(),
                (0..).take_while(|&i| *c"text".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        }
    );
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p10_forward_in_template_A >>)]
#[constructor(constructor_3, RvalueRef<p10_forward_in_template_A >)]
pub struct p10_forward_in_template_A {
    pub value: i32,
    pub copies: i32,
    pub moves: i32,
}
impl p10_forward_in_template_A {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p10_forward_in_template_A>>,
    ) {
        let other = (other.as_ptr() as *const p10_forward_in_template_A);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).copies).write((((*other).copies) + (1)));
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<p10_forward_in_template_A>) {
        let other = (other.as_ptr() as *mut p10_forward_in_template_A);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write((((*other).moves) + (1)));
        (*other).value = 0;
    }
}
impl IsNothrowMoveConstructible for p10_forward_in_template_A {
    type Type = FalseType;
}
impl IsCopyConstructible for p10_forward_in_template_A {
    type Type = TrueType;
}
pub unsafe fn make_5(
    __return: *mut p10_forward_in_template_A,
    source: *mut p10_forward_in_template_A,
) {
    p10_forward_in_template_A::constructor_2(__return, LvalueRef::bind(source));
    return;
}
pub unsafe fn make_6(
    __return: *mut p10_forward_in_template_A,
    source: *mut p10_forward_in_template_A,
) {
    p10_forward_in_template_A::constructor_3(__return, RvalueRef::bind(source));
    return;
}
pub unsafe fn test_7() {
    object!(a, p10_forward_in_template_A::constructor_1(1));
    object!(copied, p10_forward_in_template_A, |copied| make_5(
        copied, &mut a,
    ));
    assert!((((copied.value) == (1)) && ((copied.copies) == (1))) && ((copied.moves) == (0)));
    assert!(((a.value) == (1)));
    object!(moved, p10_forward_in_template_A, |moved| make_6(
        moved, &mut a,
    ));
    assert!((((moved.value) == (1)) && ((moved.copies) == (0))) && ((moved.moves) == (1)));
    assert!(((a.value) == (0)));
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p11_move_if_noexcept_NoexceptMove >>)]
#[constructor(constructor_3, RvalueRef<p11_move_if_noexcept_NoexceptMove >)]
pub struct p11_move_if_noexcept_NoexceptMove {
    pub value: i32,
}
impl p11_move_if_noexcept_NoexceptMove {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p11_move_if_noexcept_NoexceptMove>>,
    ) {
        let other = (other.as_ptr() as *const p11_move_if_noexcept_NoexceptMove);
        (&raw mut (*this).value).write((*other).value);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<p11_move_if_noexcept_NoexceptMove>,
    ) {
        let other = (other.as_ptr() as *mut p11_move_if_noexcept_NoexceptMove);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
impl IsNothrowMoveConstructible for p11_move_if_noexcept_NoexceptMove {
    type Type = TrueType;
}
impl IsCopyConstructible for p11_move_if_noexcept_NoexceptMove {
    type Type = TrueType;
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p11_move_if_noexcept_ThrowingMove >>)]
#[constructor(constructor_3, RvalueRef<p11_move_if_noexcept_ThrowingMove >)]
pub struct p11_move_if_noexcept_ThrowingMove {
    pub value: i32,
}
impl p11_move_if_noexcept_ThrowingMove {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p11_move_if_noexcept_ThrowingMove>>,
    ) {
        let other = (other.as_ptr() as *const p11_move_if_noexcept_ThrowingMove);
        (&raw mut (*this).value).write((*other).value);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<p11_move_if_noexcept_ThrowingMove>,
    ) {
        let other = (other.as_ptr() as *mut p11_move_if_noexcept_ThrowingMove);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
impl IsNothrowMoveConstructible for p11_move_if_noexcept_ThrowingMove {
    type Type = FalseType;
}
impl IsCopyConstructible for p11_move_if_noexcept_ThrowingMove {
    type Type = TrueType;
}
pub unsafe fn test_8() {
    object!(
        moved_from,
        p11_move_if_noexcept_NoexceptMove::constructor_1(1)
    );
    object!(
        moved,
        p11_move_if_noexcept_NoexceptMove::constructor_3(RvalueRef::bind(&mut moved_from))
    );
    assert!(((moved.value) == (1)) && ((moved_from.value) == (0)));
    object!(
        copied_from,
        p11_move_if_noexcept_ThrowingMove::constructor_1(2)
    );
    object!(
        copied,
        p11_move_if_noexcept_ThrowingMove::constructor_2(LvalueRef::bind(&copied_from))
    );
    assert!(((copied.value) == (2)) && ((copied_from.value) == (2)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_3();
    test_4();
    test_7();
    test_8();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
