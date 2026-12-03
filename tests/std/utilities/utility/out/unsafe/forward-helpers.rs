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
    FnPtrArg, ZeroInitializationUnsafe, ConstructibleFromUnsafe, DefaultInitializableUnsafe, Default,
)]
#[constructible_from(i32, construct, value)]
pub struct p6_forward_like_Movable {
    pub value: i32,
}
impl p6_forward_like_Movable {
    pub unsafe fn construct(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for p6_forward_like_Movable {
    unsafe fn constructor(&mut self, (other,): (LvalueRefUnsafe<Const<p6_forward_like_Movable>>,)) {
        let other = (other.as_ptr() as *const p6_forward_like_Movable);
        (&raw mut self.value).write((*other).value);
    }
}
impl CopyConstructibleUnsafe for p6_forward_like_Movable {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for p6_forward_like_Movable {
    unsafe fn constructor(&mut self, (other,): (RvalueRefUnsafe<p6_forward_like_Movable>,)) {
        let other = (other.as_ptr() as *mut p6_forward_like_Movable);
        (&raw mut self.value).write((*other).value);
        (*other).value = 0;
    }
}
impl MoveConstructibleUnsafe for p6_forward_like_Movable {}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe)]
#[memberwise(copy_constructor, move_constructor)]
pub struct p6_forward_like_Holder {
    pub member: p6_forward_like_Movable,
}
impl ConstructibleFromUnsafe<()> for p6_forward_like_Holder {
    unsafe fn constructor(&mut self, _: ()) {
        p6_forward_like_Movable::construct(&mut self.member, 1);
    }
}
impl Default for p6_forward_like_Holder {
    fn default() -> Self {
        unsafe {
            p6_forward_like_Holder {
                member: {
                    let mut __v: p6_forward_like_Movable = <p6_forward_like_Movable>::zero_init();
                    p6_forward_like_Movable::construct(&raw mut __v, 1);
                    __v
                },
            }
        }
    }
}
pub unsafe fn take_1(this: *mut p6_forward_like_Movable, self_: *mut p6_forward_like_Holder) {
    <p6_forward_like_Movable as ConstructibleFromUnsafe<(
        LvalueRefUnsafe<Const<p6_forward_like_Movable>>,
    )>>::constructor(&mut *this, (LvalueRefUnsafe::bind(&(*self_).member),));
    return;
}
pub unsafe fn take_2(this: *mut p6_forward_like_Movable, self_: *mut p6_forward_like_Holder) {
    <p6_forward_like_Movable as ConstructibleFromUnsafe<(
        RvalueRefUnsafe<p6_forward_like_Movable>,
    )>>::constructor(&mut *this, (RvalueRefUnsafe::bind(&mut (*self_).member),));
    return;
}
pub unsafe fn test_3() {
    object_unsafe!(holder, p6_forward_like_Holder);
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
    FnPtrArg, ZeroInitializationUnsafe, ConstructibleFromUnsafe, DefaultInitializableUnsafe, Default,
)]
#[constructible_from(i32, construct, value)]
pub struct p9_move_Movable {
    pub value: i32,
}
impl p9_move_Movable {
    pub unsafe fn construct(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for p9_move_Movable {
    unsafe fn constructor(&mut self, (other,): (RvalueRefUnsafe<p9_move_Movable>,)) {
        let other = (other.as_ptr() as *mut p9_move_Movable);
        (&raw mut self.value).write((*other).value);
        (*other).value = 0;
    }
}
impl MoveConstructibleUnsafe for p9_move_Movable {}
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
    object_unsafe!(source, p9_move_Movable(3));
    object_unsafe!(
        destination,
        p9_move_Movable,
        RvalueRefUnsafe::bind(&mut source)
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
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, ConstructibleFromUnsafe, DefaultInitializableUnsafe,
)]
#[constructible_from(i32, construct, value)]
pub struct p10_forward_in_template_A {
    pub value: i32,
    pub copies: i32,
    pub moves: i32,
}
impl p10_forward_in_template_A {
    pub unsafe fn construct(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for p10_forward_in_template_A {
    unsafe fn constructor(
        &mut self,
        (other,): (LvalueRefUnsafe<Const<p10_forward_in_template_A>>,),
    ) {
        let other = (other.as_ptr() as *const p10_forward_in_template_A);
        (&raw mut self.value).write((*other).value);
        (&raw mut self.copies).write((((*other).copies) + (1)));
        (&raw mut self.moves).write(0);
    }
}
impl CopyConstructibleUnsafe for p10_forward_in_template_A {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for p10_forward_in_template_A {
    unsafe fn constructor(&mut self, (other,): (RvalueRefUnsafe<p10_forward_in_template_A>,)) {
        let other = (other.as_ptr() as *mut p10_forward_in_template_A);
        (&raw mut self.value).write((*other).value);
        (&raw mut self.copies).write(0);
        (&raw mut self.moves).write((((*other).moves) + (1)));
        (*other).value = 0;
    }
}
impl MoveConstructibleUnsafe for p10_forward_in_template_A {}
impl Default for p10_forward_in_template_A {
    fn default() -> Self {
        unsafe { <p10_forward_in_template_A>::zero_init() }
    }
}
pub unsafe fn make_5(this: *mut p10_forward_in_template_A, source: *mut p10_forward_in_template_A) {
    <p10_forward_in_template_A as ConstructibleFromUnsafe<(
        LvalueRefUnsafe<Const<p10_forward_in_template_A>>,
    )>>::constructor(&mut *this, (LvalueRefUnsafe::bind(source),));
    return;
}
pub unsafe fn make_6(this: *mut p10_forward_in_template_A, source: *mut p10_forward_in_template_A) {
    <p10_forward_in_template_A as ConstructibleFromUnsafe<(
        RvalueRefUnsafe<p10_forward_in_template_A>,
    )>>::constructor(&mut *this, (RvalueRefUnsafe::bind(source),));
    return;
}
pub unsafe fn test_7() {
    object_unsafe!(a, p10_forward_in_template_A(1));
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
    FnPtrArg, ZeroInitializationUnsafe, ConstructibleFromUnsafe, DefaultInitializableUnsafe, Default,
)]
#[constructible_from(i32, construct, value)]
pub struct p11_move_if_noexcept_NoexceptMove {
    pub value: i32,
}
impl p11_move_if_noexcept_NoexceptMove {
    pub unsafe fn construct(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)>
    for p11_move_if_noexcept_NoexceptMove
{
    unsafe fn constructor(
        &mut self,
        (other,): (LvalueRefUnsafe<Const<p11_move_if_noexcept_NoexceptMove>>,),
    ) {
        let other = (other.as_ptr() as *const p11_move_if_noexcept_NoexceptMove);
        (&raw mut self.value).write((*other).value);
    }
}
impl CopyConstructibleUnsafe for p11_move_if_noexcept_NoexceptMove {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for p11_move_if_noexcept_NoexceptMove {
    unsafe fn constructor(
        &mut self,
        (other,): (RvalueRefUnsafe<p11_move_if_noexcept_NoexceptMove>,),
    ) {
        let other = (other.as_ptr() as *mut p11_move_if_noexcept_NoexceptMove);
        (&raw mut self.value).write((*other).value);
        (*other).value = 0;
    }
}
impl MoveConstructibleUnsafe for p11_move_if_noexcept_NoexceptMove {}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, ConstructibleFromUnsafe, DefaultInitializableUnsafe, Default,
)]
#[constructible_from(i32, construct, value)]
pub struct p11_move_if_noexcept_ThrowingMove {
    pub value: i32,
}
impl p11_move_if_noexcept_ThrowingMove {
    pub unsafe fn construct(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)>
    for p11_move_if_noexcept_ThrowingMove
{
    unsafe fn constructor(
        &mut self,
        (other,): (LvalueRefUnsafe<Const<p11_move_if_noexcept_ThrowingMove>>,),
    ) {
        let other = (other.as_ptr() as *const p11_move_if_noexcept_ThrowingMove);
        (&raw mut self.value).write((*other).value);
    }
}
impl CopyConstructibleUnsafe for p11_move_if_noexcept_ThrowingMove {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for p11_move_if_noexcept_ThrowingMove {
    unsafe fn constructor(
        &mut self,
        (other,): (RvalueRefUnsafe<p11_move_if_noexcept_ThrowingMove>,),
    ) {
        let other = (other.as_ptr() as *mut p11_move_if_noexcept_ThrowingMove);
        (&raw mut self.value).write((*other).value);
        (*other).value = 0;
    }
}
impl MoveConstructibleUnsafe for p11_move_if_noexcept_ThrowingMove {}
pub unsafe fn test_8() {
    object_unsafe!(moved_from, p11_move_if_noexcept_NoexceptMove(1));
    object_unsafe!(
        moved,
        p11_move_if_noexcept_NoexceptMove,
        RvalueRefUnsafe::bind(&mut moved_from)
    );
    assert!(((moved.value) == (1)) && ((moved_from.value) == (0)));
    object_unsafe!(copied_from, p11_move_if_noexcept_ThrowingMove(2));
    object_unsafe!(
        copied,
        p11_move_if_noexcept_ThrowingMove,
        LvalueRefUnsafe::bind(&copied_from)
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
