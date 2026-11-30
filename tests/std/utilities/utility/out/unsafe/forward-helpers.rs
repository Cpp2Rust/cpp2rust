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
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct p6_forward_like_Movable {
    pub value: i32,
}
impl p6_forward_like_Movable {
    pub unsafe fn construct(&mut self, mut value: i32) {
        (&raw mut self.value).write(value);
    }
}
impl CopyConstructibleUnsafe for p6_forward_like_Movable {
    unsafe fn copy_constructor(&mut self, other: *const p6_forward_like_Movable) {
        (&raw mut self.value).write((*other).value);
    }
}
impl MoveConstructibleUnsafe for p6_forward_like_Movable {
    unsafe fn move_constructor(&mut self, other: *mut p6_forward_like_Movable) {
        (&raw mut self.value).write((*other).value);
        (*other).value = 0;
    }
}
impl Clone for p6_forward_like_Movable {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: p6_forward_like_Movable = <p6_forward_like_Movable>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(
                &mut __v,
                self as *const p6_forward_like_Movable,
            );
            __v
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct p6_forward_like_Holder {
    pub member: p6_forward_like_Movable,
}
impl MoveConstructibleUnsafe for p6_forward_like_Holder {
    unsafe fn move_constructor(&mut self, _a0: *mut p6_forward_like_Holder) {
        (&raw mut self.member).write({
            let mut __v: p6_forward_like_Movable = <p6_forward_like_Movable>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*_a0).member });
            __v
        });
    }
}
impl Default for p6_forward_like_Holder {
    fn default() -> Self {
        unsafe {
            p6_forward_like_Holder {
                member: {
                    let mut __v: p6_forward_like_Movable = <p6_forward_like_Movable>::zero_init();
                    p6_forward_like_Movable::construct(&mut __v, { 1 });
                    __v
                },
            }
        }
    }
}
pub unsafe fn take_1(self_: *mut p6_forward_like_Holder) -> p6_forward_like_Movable {
    return {
        let mut __v: p6_forward_like_Movable = <p6_forward_like_Movable>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &(*self_).member });
        __v
    };
}
pub unsafe fn take_2(self_: *mut p6_forward_like_Holder) -> p6_forward_like_Movable {
    return {
        let mut __v: p6_forward_like_Movable = <p6_forward_like_Movable>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*self_).member });
        __v
    };
}
pub unsafe fn test_3() {
    let mut holder: p6_forward_like_Holder = <p6_forward_like_Holder>::default();
    let mut copied: p6_forward_like_Movable = (unsafe { take_1(&mut holder) });
    assert!(((copied.value) == (1)) && ((holder.member.value) == (1)));
    let mut moved: p6_forward_like_Movable = (unsafe { take_2(&mut holder) });
    assert!(((moved.value) == (1)) && ((holder.member.value) == (0)));
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DestructibleUnsafe, Default)]
#[cpp_from(i32, construct, value)]
pub struct p9_move_Movable {
    pub value: i32,
}
impl p9_move_Movable {
    pub unsafe fn construct(&mut self, mut value: i32) {
        (&raw mut self.value).write(value);
    }
}
impl MoveConstructibleUnsafe for p9_move_Movable {
    unsafe fn move_constructor(&mut self, other: *mut p9_move_Movable) {
        (&raw mut self.value).write((*other).value);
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
    let mut source: p9_move_Movable = {
        let mut __v: p9_move_Movable = <p9_move_Movable>::zero_init();
        p9_move_Movable::construct(&mut __v, { 3 });
        __v
    };
    let mut destination: p9_move_Movable = {
        let mut __v: p9_move_Movable = <p9_move_Movable>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut source });
        __v
    };
    assert!(((destination.value) == (3)) && ((source.value) == (0)));
    let mut strings: Vec<Vec<libc::c_char>> = Vec::new();
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"text".as_ptr(),
        (0..).take_while(|&i| *c"text".as_ptr().add(i) != 0).count() + 1,
    )
    .to_vec();
    {
        let __a1 = std::mem::replace(&mut text, vec![0]);
        strings.push(__a1)
    };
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
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_from(i32, construct, value)]
pub struct p10_forward_in_template_A {
    pub value: i32,
    pub copies: i32,
    pub moves: i32,
}
impl p10_forward_in_template_A {
    pub unsafe fn construct(&mut self, mut value: i32) {
        (&raw mut self.value).write(value);
        (&raw mut self.copies).write(0);
        (&raw mut self.moves).write(0);
    }
}
impl CopyConstructibleUnsafe for p10_forward_in_template_A {
    unsafe fn copy_constructor(&mut self, other: *const p10_forward_in_template_A) {
        (&raw mut self.value).write((*other).value);
        (&raw mut self.copies).write((((*other).copies) + (1)));
        (&raw mut self.moves).write(0);
    }
}
impl MoveConstructibleUnsafe for p10_forward_in_template_A {
    unsafe fn move_constructor(&mut self, other: *mut p10_forward_in_template_A) {
        (&raw mut self.value).write((*other).value);
        (&raw mut self.copies).write(0);
        (&raw mut self.moves).write((((*other).moves) + (1)));
        (*other).value = 0;
    }
}
impl Clone for p10_forward_in_template_A {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: p10_forward_in_template_A = <p10_forward_in_template_A>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(
                &mut __v,
                self as *const p10_forward_in_template_A,
            );
            __v
        }
    }
}
impl Default for p10_forward_in_template_A {
    fn default() -> Self {
        unsafe { <p10_forward_in_template_A>::zero_init() }
    }
}
pub unsafe fn make_5(source: *mut p10_forward_in_template_A) -> p10_forward_in_template_A {
    return {
        let mut __v: p10_forward_in_template_A = <p10_forward_in_template_A>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { source });
        __v
    };
}
pub unsafe fn make_6(source: *mut p10_forward_in_template_A) -> p10_forward_in_template_A {
    return {
        let mut __v: p10_forward_in_template_A = <p10_forward_in_template_A>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { source });
        __v
    };
}
pub unsafe fn test_7() {
    let mut a: p10_forward_in_template_A = {
        let mut __v: p10_forward_in_template_A = <p10_forward_in_template_A>::zero_init();
        p10_forward_in_template_A::construct(&mut __v, { 1 });
        __v
    };
    let mut copied: p10_forward_in_template_A = (unsafe { make_5(&mut a) });
    assert!((((copied.value) == (1)) && ((copied.copies) == (1))) && ((copied.moves) == (0)));
    assert!(((a.value) == (1)));
    let mut moved: p10_forward_in_template_A = (unsafe { make_6(&mut a) });
    assert!((((moved.value) == (1)) && ((moved.copies) == (0))) && ((moved.moves) == (1)));
    assert!(((a.value) == (0)));
}
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct p11_move_if_noexcept_NoexceptMove {
    pub value: i32,
}
impl p11_move_if_noexcept_NoexceptMove {
    pub unsafe fn construct(&mut self, mut value: i32) {
        (&raw mut self.value).write(value);
    }
}
impl CopyConstructibleUnsafe for p11_move_if_noexcept_NoexceptMove {
    unsafe fn copy_constructor(&mut self, other: *const p11_move_if_noexcept_NoexceptMove) {
        (&raw mut self.value).write((*other).value);
    }
}
impl MoveConstructibleUnsafe for p11_move_if_noexcept_NoexceptMove {
    unsafe fn move_constructor(&mut self, other: *mut p11_move_if_noexcept_NoexceptMove) {
        (&raw mut self.value).write((*other).value);
        (*other).value = 0;
    }
}
impl Clone for p11_move_if_noexcept_NoexceptMove {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: p11_move_if_noexcept_NoexceptMove =
                <p11_move_if_noexcept_NoexceptMove>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(
                &mut __v,
                self as *const p11_move_if_noexcept_NoexceptMove,
            );
            __v
        }
    }
}
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct p11_move_if_noexcept_ThrowingMove {
    pub value: i32,
}
impl p11_move_if_noexcept_ThrowingMove {
    pub unsafe fn construct(&mut self, mut value: i32) {
        (&raw mut self.value).write(value);
    }
}
impl CopyConstructibleUnsafe for p11_move_if_noexcept_ThrowingMove {
    unsafe fn copy_constructor(&mut self, other: *const p11_move_if_noexcept_ThrowingMove) {
        (&raw mut self.value).write((*other).value);
    }
}
impl MoveConstructibleUnsafe for p11_move_if_noexcept_ThrowingMove {
    unsafe fn move_constructor(&mut self, other: *mut p11_move_if_noexcept_ThrowingMove) {
        (&raw mut self.value).write((*other).value);
        (*other).value = 0;
    }
}
impl Clone for p11_move_if_noexcept_ThrowingMove {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: p11_move_if_noexcept_ThrowingMove =
                <p11_move_if_noexcept_ThrowingMove>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(
                &mut __v,
                self as *const p11_move_if_noexcept_ThrowingMove,
            );
            __v
        }
    }
}
pub unsafe fn test_8() {
    let mut moved_from: p11_move_if_noexcept_NoexceptMove = {
        let mut __v: p11_move_if_noexcept_NoexceptMove =
            <p11_move_if_noexcept_NoexceptMove>::zero_init();
        p11_move_if_noexcept_NoexceptMove::construct(&mut __v, { 1 });
        __v
    };
    let mut moved: p11_move_if_noexcept_NoexceptMove = {
        let mut __v: p11_move_if_noexcept_NoexceptMove =
            <p11_move_if_noexcept_NoexceptMove>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut moved_from });
        __v
    };
    assert!(((moved.value) == (1)) && ((moved_from.value) == (0)));
    let mut copied_from: p11_move_if_noexcept_ThrowingMove = {
        let mut __v: p11_move_if_noexcept_ThrowingMove =
            <p11_move_if_noexcept_ThrowingMove>::zero_init();
        p11_move_if_noexcept_ThrowingMove::construct(&mut __v, { 2 });
        __v
    };
    let mut copied: p11_move_if_noexcept_ThrowingMove = {
        let mut __v: p11_move_if_noexcept_ThrowingMove =
            <p11_move_if_noexcept_ThrowingMove>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &copied_from });
        __v
    };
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
