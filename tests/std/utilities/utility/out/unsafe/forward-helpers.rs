extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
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
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default, ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<p6_forward_like_Movable >>)]
#[constructor(constructor_3, RvalueRefUnsafe<p6_forward_like_Movable >)]
pub struct p6_forward_like_Movable {
    pub value: i32,
}
impl p6_forward_like_Movable {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRefUnsafe<Const<p6_forward_like_Movable>>,
    ) {
        let other = (other.as_ptr() as *const p6_forward_like_Movable);
        (&raw mut (*this).value).write((*other).value);
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRefUnsafe<p6_forward_like_Movable>) {
        let other = (other.as_ptr() as *mut p6_forward_like_Movable);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe)]
#[memberwise(copy_constructor, move_constructor)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct p6_forward_like_Holder {
    pub member: p6_forward_like_Movable,
}
impl p6_forward_like_Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        p6_forward_like_Movable::constructor_1(&raw mut (*this).member, 1);
    }
}
impl Default for p6_forward_like_Holder {
    fn default() -> Self {
        unsafe {
            p6_forward_like_Holder {
                member: {
                    let mut __v: p6_forward_like_Movable = ZeroInitializationUnsafe::zero_init();
                    p6_forward_like_Movable::constructor_1(&raw mut __v, 1);
                    __v
                },
            }
        }
    }
}
pub unsafe fn take_1(__return: *mut p6_forward_like_Movable, self_: *mut p6_forward_like_Holder) {
    p6_forward_like_Movable::constructor_2(__return, LvalueRefUnsafe::bind(&(*self_).member));
    return;
}
pub unsafe fn take_2(__return: *mut p6_forward_like_Movable, self_: *mut p6_forward_like_Holder) {
    p6_forward_like_Movable::constructor_3(__return, RvalueRefUnsafe::bind(&mut (*self_).member));
    return;
}
pub unsafe fn test_3() {
    object_unsafe!(holder, p6_forward_like_Holder::constructor_1());
    object_unsafe!(copied, p6_forward_like_Movable, |copied| (unsafe {
        take_1(copied, &mut holder)
    }));
    assert!(((copied.value) == (1)) && ((holder.member.value) == (1)));
    object_unsafe!(moved, p6_forward_like_Movable, |moved| (unsafe {
        take_2(moved, &mut holder)
    }));
    assert!(((moved.value) == (1)) && ((holder.member.value) == (0)));
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default, ConversionsUnsafe,
)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, RvalueRefUnsafe<p9_move_Movable >)]
pub struct p9_move_Movable {
    pub value: i32,
}
impl p9_move_Movable {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: RvalueRefUnsafe<p9_move_Movable>) {
        let other = (other.as_ptr() as *mut p9_move_Movable);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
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
    object_unsafe!(source, p9_move_Movable::constructor_1(3));
    object_unsafe!(
        destination,
        p9_move_Movable::constructor_2(RvalueRefUnsafe::bind(&mut source))
    );
    assert!(((destination.value) == (3)) && ((source.value) == (0)));
    let mut strings: Vec<Vec<libc::c_char>> = Vec::new();
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"text".as_ptr(),
        (0..).take_while(|&i| *c"text".as_ptr().add(i) != 0).count() + 1,
    )
    .to_vec();
    strings.push_moved(&mut text);
    assert!(
        strings[(0_usize)] == {
            std::slice::from_raw_parts(
                c"text".as_ptr(),
                (0..).take_while(|&i| *c"text".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        }
    );
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<p10_forward_in_template_A >>)]
#[constructor(constructor_3, RvalueRefUnsafe<p10_forward_in_template_A >)]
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
        other: LvalueRefUnsafe<Const<p10_forward_in_template_A>>,
    ) {
        let other = (other.as_ptr() as *const p10_forward_in_template_A);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).copies).write((((*other).copies) + (1)));
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRefUnsafe<p10_forward_in_template_A>,
    ) {
        let other = (other.as_ptr() as *mut p10_forward_in_template_A);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write((((*other).moves) + (1)));
        (*other).value = 0;
    }
}
impl Default for p10_forward_in_template_A {
    fn default() -> Self {
        unsafe { <p10_forward_in_template_A>::zero_init() }
    }
}
pub unsafe fn make_5(
    __return: *mut p10_forward_in_template_A,
    source: *mut p10_forward_in_template_A,
) {
    p10_forward_in_template_A::constructor_2(__return, LvalueRefUnsafe::bind(source));
    return;
}
pub unsafe fn make_6(
    __return: *mut p10_forward_in_template_A,
    source: *mut p10_forward_in_template_A,
) {
    p10_forward_in_template_A::constructor_3(__return, RvalueRefUnsafe::bind(source));
    return;
}
pub unsafe fn test_7() {
    object_unsafe!(a, p10_forward_in_template_A::constructor_1(1));
    object_unsafe!(copied, p10_forward_in_template_A, |copied| (unsafe {
        make_5(copied, &mut a)
    }));
    assert!((((copied.value) == (1)) && ((copied.copies) == (1))) && ((copied.moves) == (0)));
    assert!(((a.value) == (1)));
    object_unsafe!(moved, p10_forward_in_template_A, |moved| (unsafe {
        make_6(moved, &mut a)
    }));
    assert!((((moved.value) == (1)) && ((moved.copies) == (0))) && ((moved.moves) == (1)));
    assert!(((a.value) == (0)));
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default, ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<p11_move_if_noexcept_NoexceptMove >>)]
#[constructor(constructor_3, RvalueRefUnsafe<p11_move_if_noexcept_NoexceptMove >)]
pub struct p11_move_if_noexcept_NoexceptMove {
    pub value: i32,
}
impl p11_move_if_noexcept_NoexceptMove {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRefUnsafe<Const<p11_move_if_noexcept_NoexceptMove>>,
    ) {
        let other = (other.as_ptr() as *const p11_move_if_noexcept_NoexceptMove);
        (&raw mut (*this).value).write((*other).value);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRefUnsafe<p11_move_if_noexcept_NoexceptMove>,
    ) {
        let other = (other.as_ptr() as *mut p11_move_if_noexcept_NoexceptMove);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default, ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<p11_move_if_noexcept_ThrowingMove >>)]
#[constructor(constructor_3, RvalueRefUnsafe<p11_move_if_noexcept_ThrowingMove >)]
pub struct p11_move_if_noexcept_ThrowingMove {
    pub value: i32,
}
impl p11_move_if_noexcept_ThrowingMove {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRefUnsafe<Const<p11_move_if_noexcept_ThrowingMove>>,
    ) {
        let other = (other.as_ptr() as *const p11_move_if_noexcept_ThrowingMove);
        (&raw mut (*this).value).write((*other).value);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRefUnsafe<p11_move_if_noexcept_ThrowingMove>,
    ) {
        let other = (other.as_ptr() as *mut p11_move_if_noexcept_ThrowingMove);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
pub unsafe fn test_8() {
    object_unsafe!(
        moved_from,
        p11_move_if_noexcept_NoexceptMove::constructor_1(1)
    );
    object_unsafe!(
        moved,
        p11_move_if_noexcept_NoexceptMove::constructor_3(RvalueRefUnsafe::bind(&mut moved_from))
    );
    assert!(((moved.value) == (1)) && ((moved_from.value) == (0)));
    object_unsafe!(
        copied_from,
        p11_move_if_noexcept_ThrowingMove::constructor_1(2)
    );
    object_unsafe!(
        copied,
        p11_move_if_noexcept_ThrowingMove::constructor_2(LvalueRefUnsafe::bind(&copied_from))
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
    (unsafe { test_0() });
    (unsafe { test_3() });
    (unsafe { test_4() });
    (unsafe { test_7() });
    (unsafe { test_8() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
