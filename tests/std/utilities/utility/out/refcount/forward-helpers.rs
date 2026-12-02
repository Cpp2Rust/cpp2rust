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
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    CopyAssignable,
    MoveAssignable,
    Swappable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct p6_forward_like_Movable {
    #[offset(0)]
    pub value: i32,
}
impl CopyConstructible for p6_forward_like_Movable {
    fn copy_constructor(this: &Ptr<Self>, other: Ptr<p6_forward_like_Movable>) {
        field!((*this), value).write(other.with(|__s| __s.value));
    }
}
impl MoveConstructible for p6_forward_like_Movable {
    fn move_constructor(this: &Ptr<Self>, other: Ptr<p6_forward_like_Movable>) {
        field!((*this), value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
impl Clone for p6_forward_like_Movable {
    fn clone(&self) -> Self {
        let __src: Value<p6_forward_like_Movable> =
            Rc::new(RefCell::new(p6_forward_like_Movable {
                value: self.value.clone(),
            }));
        let __v: Value<p6_forward_like_Movable> =
            Rc::new(RefCell::new(<p6_forward_like_Movable>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    CopyAssignable,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_constructor, move_constructor)]
#[byte_size(4)]
pub struct p6_forward_like_Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub member: p6_forward_like_Movable,
}
impl DefaultConstructible for p6_forward_like_Holder {
    fn default_constructor(this: &Ptr<Self>) {
        {
            p6_forward_like_HolderImpl::construct_1(this);
        }
    }
}
impl Default for p6_forward_like_Holder {
    fn default() -> Self {
        {
            p6_forward_like_Holder {
                member: {
                    let __v: Value<p6_forward_like_Movable> =
                        Rc::new(RefCell::new(<p6_forward_like_Movable>::zero_init()));
                    p6_forward_like_MovableImpl::construct(&__v.as_pointer(), { 1 });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            }
        }
    }
}
pub fn take_1(this: Ptr<p6_forward_like_Movable>, self_: Ptr<p6_forward_like_Holder>) {
    CopyConstructible::copy_constructor(&this, { field_ptr!(self_, member) });
    return;
}
pub fn take_2(this: Ptr<p6_forward_like_Movable>, self_: Ptr<p6_forward_like_Holder>) {
    MoveConstructible::move_constructor(&this, { field_ptr!(self_, member) });
    return;
}
pub fn test_3() {
    let holder: Value<p6_forward_like_Holder> =
        Rc::new(RefCell::new(<p6_forward_like_Holder>::zero_init()));
    p6_forward_like_HolderImpl::construct_1(&holder.as_pointer());
    let copied: Value<p6_forward_like_Movable> =
        Rc::new(RefCell::new(<p6_forward_like_Movable>::zero_init()));
    ({ take_1(Ptr::clone(&copied.as_pointer()), holder.as_pointer()) });
    assert!(({ (*copied.borrow()).value } == 1) && ({ (*holder.borrow()).member.value } == 1));
    let moved: Value<p6_forward_like_Movable> =
        Rc::new(RefCell::new(<p6_forward_like_Movable>::zero_init()));
    ({ take_2(Ptr::clone(&moved.as_pointer()), holder.as_pointer()) });
    assert!(({ (*moved.borrow()).value } == 1) && ({ (*holder.borrow()).member.value } == 0));
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct p9_move_Movable {
    #[offset(0)]
    pub value: i32,
}
impl MoveConstructible for p9_move_Movable {
    fn move_constructor(this: &Ptr<Self>, other: Ptr<p9_move_Movable>) {
        field!((*this), value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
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
    let source: Value<p9_move_Movable> = Rc::new(RefCell::new(<p9_move_Movable>::zero_init()));
    p9_move_MovableImpl::construct(&source.as_pointer(), { 3 });
    let destination: Value<p9_move_Movable> = Rc::new(RefCell::new(<p9_move_Movable>::zero_init()));
    MoveConstructible::move_constructor(&destination.as_pointer(), { source.as_pointer() });
    assert!(({ (*destination.borrow()).value } == 3) && ({ (*source.borrow()).value } == 0));
    let strings: Value<Vec<Vec<i8>>> = Rc::new(RefCell::new(Vec::new()));
    let mut text: Vec<i8> = {
        let mut __bytes = Ptr::<i8>::from_string_literal(b"text").to_c_bytes();
        __bytes.push(0);
        __bytes
    };
    {
        let __a1 = std::mem::replace(&mut text, vec![0]);
        (*strings.borrow_mut()).push(__a1)
    };
    assert!(
        ({
            match (strings.decay().offset(0_usize),) {
                (__tmp_0,) => Ptr::<i8>::from_string_literal(b"text").with_c_str(|__s| {
                    (*__tmp_0.upgrade().deref())
                        [..(*__tmp_0.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }
        })
    );
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    CopyAssignable,
    MoveAssignable,
    Swappable,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(12)]
pub struct p10_forward_in_template_A {
    #[offset(0)]
    pub value: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl CopyConstructible for p10_forward_in_template_A {
    fn copy_constructor(this: &Ptr<Self>, other: Ptr<p10_forward_in_template_A>) {
        field!((*this), value).write(other.with(|__s| __s.value));
        field!((*this), copies).write((other.with(|__s| __s.copies) + 1));
        field!((*this), moves).write(0);
    }
}
impl MoveConstructible for p10_forward_in_template_A {
    fn move_constructor(this: &Ptr<Self>, other: Ptr<p10_forward_in_template_A>) {
        field!((*this), value).write(other.with(|__s| __s.value));
        field!((*this), copies).write(0);
        field!((*this), moves).write((other.with(|__s| __s.moves) + 1));
        field!(other, value).write(0);
    }
}
impl Clone for p10_forward_in_template_A {
    fn clone(&self) -> Self {
        let __src: Value<p10_forward_in_template_A> =
            Rc::new(RefCell::new(p10_forward_in_template_A {
                value: self.value.clone(),
                copies: self.copies.clone(),
                moves: self.moves.clone(),
            }));
        let __v: Value<p10_forward_in_template_A> =
            Rc::new(RefCell::new(<p10_forward_in_template_A>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
impl Default for p10_forward_in_template_A {
    fn default() -> Self {
        { <p10_forward_in_template_A>::zero_init() }
    }
}
pub fn make_5(this: Ptr<p10_forward_in_template_A>, source: Ptr<p10_forward_in_template_A>) {
    CopyConstructible::copy_constructor(&this, { (source).clone() });
    return;
}
pub fn make_6(this: Ptr<p10_forward_in_template_A>, source: Ptr<p10_forward_in_template_A>) {
    MoveConstructible::move_constructor(&this, { (source).clone() });
    return;
}
pub fn test_7() {
    let a: Value<p10_forward_in_template_A> =
        Rc::new(RefCell::new(<p10_forward_in_template_A>::zero_init()));
    p10_forward_in_template_AImpl::construct(&a.as_pointer(), { 1 });
    let copied: Value<p10_forward_in_template_A> =
        Rc::new(RefCell::new(<p10_forward_in_template_A>::zero_init()));
    ({ make_5(Ptr::clone(&copied.as_pointer()), a.as_pointer()) });
    assert!(
        (({ (*copied.borrow()).value } == 1) && ({ (*copied.borrow()).copies } == 1))
            && ({ (*copied.borrow()).moves } == 0)
    );
    assert!(({ (*a.borrow()).value } == 1));
    let moved: Value<p10_forward_in_template_A> =
        Rc::new(RefCell::new(<p10_forward_in_template_A>::zero_init()));
    ({ make_6(Ptr::clone(&moved.as_pointer()), a.as_pointer()) });
    assert!(
        (({ (*moved.borrow()).value } == 1) && ({ (*moved.borrow()).copies } == 0))
            && ({ (*moved.borrow()).moves } == 1)
    );
    assert!(({ (*a.borrow()).value } == 0));
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    CopyAssignable,
    MoveAssignable,
    Swappable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct p11_move_if_noexcept_NoexceptMove {
    #[offset(0)]
    pub value: i32,
}
impl CopyConstructible for p11_move_if_noexcept_NoexceptMove {
    fn copy_constructor(this: &Ptr<Self>, other: Ptr<p11_move_if_noexcept_NoexceptMove>) {
        field!((*this), value).write(other.with(|__s| __s.value));
    }
}
impl MoveConstructible for p11_move_if_noexcept_NoexceptMove {
    fn move_constructor(this: &Ptr<Self>, other: Ptr<p11_move_if_noexcept_NoexceptMove>) {
        field!((*this), value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
impl Clone for p11_move_if_noexcept_NoexceptMove {
    fn clone(&self) -> Self {
        let __src: Value<p11_move_if_noexcept_NoexceptMove> =
            Rc::new(RefCell::new(p11_move_if_noexcept_NoexceptMove {
                value: self.value.clone(),
            }));
        let __v: Value<p11_move_if_noexcept_NoexceptMove> = Rc::new(RefCell::new(
            <p11_move_if_noexcept_NoexceptMove>::zero_init(),
        ));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    CopyAssignable,
    MoveAssignable,
    Swappable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct p11_move_if_noexcept_ThrowingMove {
    #[offset(0)]
    pub value: i32,
}
impl CopyConstructible for p11_move_if_noexcept_ThrowingMove {
    fn copy_constructor(this: &Ptr<Self>, other: Ptr<p11_move_if_noexcept_ThrowingMove>) {
        field!((*this), value).write(other.with(|__s| __s.value));
    }
}
impl MoveConstructible for p11_move_if_noexcept_ThrowingMove {
    fn move_constructor(this: &Ptr<Self>, other: Ptr<p11_move_if_noexcept_ThrowingMove>) {
        field!((*this), value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
impl Clone for p11_move_if_noexcept_ThrowingMove {
    fn clone(&self) -> Self {
        let __src: Value<p11_move_if_noexcept_ThrowingMove> =
            Rc::new(RefCell::new(p11_move_if_noexcept_ThrowingMove {
                value: self.value.clone(),
            }));
        let __v: Value<p11_move_if_noexcept_ThrowingMove> = Rc::new(RefCell::new(
            <p11_move_if_noexcept_ThrowingMove>::zero_init(),
        ));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
pub fn test_8() {
    let moved_from: Value<p11_move_if_noexcept_NoexceptMove> = Rc::new(RefCell::new(
        <p11_move_if_noexcept_NoexceptMove>::zero_init(),
    ));
    p11_move_if_noexcept_NoexceptMoveImpl::construct(&moved_from.as_pointer(), { 1 });
    let moved: Value<p11_move_if_noexcept_NoexceptMove> = Rc::new(RefCell::new(
        <p11_move_if_noexcept_NoexceptMove>::zero_init(),
    ));
    MoveConstructible::move_constructor(&moved.as_pointer(), { moved_from.as_pointer() });
    assert!(({ (*moved.borrow()).value } == 1) && ({ (*moved_from.borrow()).value } == 0));
    let copied_from: Value<p11_move_if_noexcept_ThrowingMove> = Rc::new(RefCell::new(
        <p11_move_if_noexcept_ThrowingMove>::zero_init(),
    ));
    p11_move_if_noexcept_ThrowingMoveImpl::construct(&copied_from.as_pointer(), { 2 });
    let copied: Value<p11_move_if_noexcept_ThrowingMove> = Rc::new(RefCell::new(
        <p11_move_if_noexcept_ThrowingMove>::zero_init(),
    ));
    CopyConstructible::copy_constructor(&copied.as_pointer(), { copied_from.as_pointer() });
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
pub trait p10_forward_in_template_AImpl {
    fn construct(&self, value: i32);
}
impl p10_forward_in_template_AImpl for Ptr<p10_forward_in_template_A> {
    fn construct(&self, mut value: i32) {
        field!((*self), value).write(value);
        field!((*self), copies).write(0);
        field!((*self), moves).write(0);
    }
}
pub trait p11_move_if_noexcept_NoexceptMoveImpl {
    fn construct(&self, value: i32);
}
impl p11_move_if_noexcept_NoexceptMoveImpl for Ptr<p11_move_if_noexcept_NoexceptMove> {
    fn construct(&self, mut value: i32) {
        field!((*self), value).write(value);
    }
}
pub trait p11_move_if_noexcept_ThrowingMoveImpl {
    fn construct(&self, value: i32);
}
impl p11_move_if_noexcept_ThrowingMoveImpl for Ptr<p11_move_if_noexcept_ThrowingMove> {
    fn construct(&self, mut value: i32) {
        field!((*self), value).write(value);
    }
}
pub trait p6_forward_like_HolderImpl {
    fn construct_1(&self);
}
impl p6_forward_like_HolderImpl for Ptr<p6_forward_like_Holder> {
    fn construct_1(&self) {
        p6_forward_like_MovableImpl::construct(&field_ptr!(self, member), { 1 });
    }
}
pub trait p6_forward_like_MovableImpl {
    fn construct(&self, value: i32);
}
impl p6_forward_like_MovableImpl for Ptr<p6_forward_like_Movable> {
    fn construct(&self, mut value: i32) {
        field!((*self), value).write(value);
    }
}
pub trait p9_move_MovableImpl {
    fn construct(&self, value: i32);
}
impl p9_move_MovableImpl for Ptr<p9_move_Movable> {
    fn construct(&self, mut value: i32) {
        field!((*self), value).write(value);
    }
}
pub fn __cpp2rust_init_globals() {}
