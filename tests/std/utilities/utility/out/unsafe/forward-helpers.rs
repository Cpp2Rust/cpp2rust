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
#[derive(VaArg, FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct p6_forward_like_Movable {
    pub value: i32,
}
impl p6_forward_like_Movable {
    pub unsafe fn new(&mut self, mut value: i32) {
        (self as *mut Self).write(p6_forward_like_Movable { value: value });
    }
    pub unsafe fn copy_from(&mut self, other: *const p6_forward_like_Movable) {
        (self as *mut Self).write(p6_forward_like_Movable {
            value: (*other).value,
        });
    }
    pub unsafe fn move_from(&mut self, other: *mut p6_forward_like_Movable) {
        (self as *mut Self).write(p6_forward_like_Movable {
            value: (*other).value,
        });
        (*other).value = 0;
    }
}
impl Clone for p6_forward_like_Movable {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<p6_forward_like_Movable>::uninit();
            p6_forward_like_Movable::copy_from(
                &mut *__v.as_mut_ptr(),
                self as *const p6_forward_like_Movable,
            );
            __v.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, MoveCtorUnsafe)]
pub struct p6_forward_like_Holder {
    pub member: p6_forward_like_Movable,
}
impl p6_forward_like_Holder {
    pub unsafe fn move_from(&mut self, _a0: *mut p6_forward_like_Holder) {
        (self as *mut Self).write(p6_forward_like_Holder {
            member: {
                let mut __v = ::std::mem::MaybeUninit::<p6_forward_like_Movable>::uninit();
                p6_forward_like_Movable::move_from(&mut *__v.as_mut_ptr(), { &mut (*_a0).member });
                __v.assume_init()
            },
        });
    }
}
impl Default for p6_forward_like_Holder {
    fn default() -> Self {
        unsafe {
            p6_forward_like_Holder {
                member: {
                    let mut __v = ::std::mem::MaybeUninit::<p6_forward_like_Movable>::uninit();
                    p6_forward_like_Movable::new(&mut *__v.as_mut_ptr(), { 1 });
                    __v.assume_init()
                },
            }
        }
    }
}
pub unsafe fn take_1(self_: *mut p6_forward_like_Holder) -> p6_forward_like_Movable {
    return {
        let mut __v = ::std::mem::MaybeUninit::<p6_forward_like_Movable>::uninit();
        p6_forward_like_Movable::copy_from(&mut *__v.as_mut_ptr(), { &(*self_).member });
        __v.assume_init()
    };
}
pub unsafe fn take_2(self_: *mut p6_forward_like_Holder) -> p6_forward_like_Movable {
    return {
        let mut __v = ::std::mem::MaybeUninit::<p6_forward_like_Movable>::uninit();
        p6_forward_like_Movable::move_from(&mut *__v.as_mut_ptr(), { &mut (*self_).member });
        __v.assume_init()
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
#[derive(FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct p9_move_Movable {
    pub value: i32,
}
impl p9_move_Movable {
    pub unsafe fn new(&mut self, mut value: i32) {
        (self as *mut Self).write(p9_move_Movable { value: value });
    }
    pub unsafe fn move_from(&mut self, other: *mut p9_move_Movable) {
        (self as *mut Self).write(p9_move_Movable {
            value: (*other).value,
        });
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
        let mut __v = ::std::mem::MaybeUninit::<p9_move_Movable>::uninit();
        p9_move_Movable::new(&mut *__v.as_mut_ptr(), { 3 });
        __v.assume_init()
    };
    let mut destination: p9_move_Movable = {
        let mut __v = ::std::mem::MaybeUninit::<p9_move_Movable>::uninit();
        p9_move_Movable::move_from(&mut *__v.as_mut_ptr(), { &mut source });
        __v.assume_init()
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
#[derive(VaArg, FnPtrArg, MoveCtorUnsafe, CppFromUnsafe)]
#[cpp_from(i32, new, value)]
pub struct p10_forward_in_template_A {
    pub value: i32,
    pub copies: i32,
    pub moves: i32,
}
impl p10_forward_in_template_A {
    pub unsafe fn new(&mut self, mut value: i32) {
        (self as *mut Self).write(p10_forward_in_template_A {
            value: value,
            copies: 0,
            moves: 0,
        });
    }
    pub unsafe fn copy_from(&mut self, other: *const p10_forward_in_template_A) {
        (self as *mut Self).write(p10_forward_in_template_A {
            value: (*other).value,
            copies: (((*other).copies) + (1)),
            moves: 0,
        });
    }
    pub unsafe fn move_from(&mut self, other: *mut p10_forward_in_template_A) {
        (self as *mut Self).write(p10_forward_in_template_A {
            value: (*other).value,
            copies: 0,
            moves: (((*other).moves) + (1)),
        });
        (*other).value = 0;
    }
}
impl Clone for p10_forward_in_template_A {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<p10_forward_in_template_A>::uninit();
            p10_forward_in_template_A::copy_from(
                &mut *__v.as_mut_ptr(),
                self as *const p10_forward_in_template_A,
            );
            __v.assume_init()
        }
    }
}
impl Default for p10_forward_in_template_A {
    fn default() -> Self {
        unsafe {
            p10_forward_in_template_A {
                value: 0_i32,
                copies: 0,
                moves: 0,
            }
        }
    }
}
pub unsafe fn make_5(source: *mut p10_forward_in_template_A) -> p10_forward_in_template_A {
    return {
        let mut __v = ::std::mem::MaybeUninit::<p10_forward_in_template_A>::uninit();
        p10_forward_in_template_A::copy_from(&mut *__v.as_mut_ptr(), { source });
        __v.assume_init()
    };
}
pub unsafe fn make_6(source: *mut p10_forward_in_template_A) -> p10_forward_in_template_A {
    return {
        let mut __v = ::std::mem::MaybeUninit::<p10_forward_in_template_A>::uninit();
        p10_forward_in_template_A::move_from(&mut *__v.as_mut_ptr(), { source });
        __v.assume_init()
    };
}
pub unsafe fn test_7() {
    let mut a: p10_forward_in_template_A = {
        let mut __v = ::std::mem::MaybeUninit::<p10_forward_in_template_A>::uninit();
        p10_forward_in_template_A::new(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    };
    let mut copied: p10_forward_in_template_A = (unsafe { make_5(&mut a) });
    assert!((((copied.value) == (1)) && ((copied.copies) == (1))) && ((copied.moves) == (0)));
    assert!(((a.value) == (1)));
    let mut moved: p10_forward_in_template_A = (unsafe { make_6(&mut a) });
    assert!((((moved.value) == (1)) && ((moved.copies) == (0))) && ((moved.moves) == (1)));
    assert!(((a.value) == (0)));
}
#[repr(C)]
#[derive(VaArg, FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct p11_move_if_noexcept_NoexceptMove {
    pub value: i32,
}
impl p11_move_if_noexcept_NoexceptMove {
    pub unsafe fn new(&mut self, mut value: i32) {
        (self as *mut Self).write(p11_move_if_noexcept_NoexceptMove { value: value });
    }
    pub unsafe fn copy_from(&mut self, other: *const p11_move_if_noexcept_NoexceptMove) {
        (self as *mut Self).write(p11_move_if_noexcept_NoexceptMove {
            value: (*other).value,
        });
    }
    pub unsafe fn move_from(&mut self, other: *mut p11_move_if_noexcept_NoexceptMove) {
        (self as *mut Self).write(p11_move_if_noexcept_NoexceptMove {
            value: (*other).value,
        });
        (*other).value = 0;
    }
}
impl Clone for p11_move_if_noexcept_NoexceptMove {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<p11_move_if_noexcept_NoexceptMove>::uninit();
            p11_move_if_noexcept_NoexceptMove::copy_from(
                &mut *__v.as_mut_ptr(),
                self as *const p11_move_if_noexcept_NoexceptMove,
            );
            __v.assume_init()
        }
    }
}
#[repr(C)]
#[derive(VaArg, FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct p11_move_if_noexcept_ThrowingMove {
    pub value: i32,
}
impl p11_move_if_noexcept_ThrowingMove {
    pub unsafe fn new(&mut self, mut value: i32) {
        (self as *mut Self).write(p11_move_if_noexcept_ThrowingMove { value: value });
    }
    pub unsafe fn copy_from(&mut self, other: *const p11_move_if_noexcept_ThrowingMove) {
        (self as *mut Self).write(p11_move_if_noexcept_ThrowingMove {
            value: (*other).value,
        });
    }
    pub unsafe fn move_from(&mut self, other: *mut p11_move_if_noexcept_ThrowingMove) {
        (self as *mut Self).write(p11_move_if_noexcept_ThrowingMove {
            value: (*other).value,
        });
        (*other).value = 0;
    }
}
impl Clone for p11_move_if_noexcept_ThrowingMove {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<p11_move_if_noexcept_ThrowingMove>::uninit();
            p11_move_if_noexcept_ThrowingMove::copy_from(
                &mut *__v.as_mut_ptr(),
                self as *const p11_move_if_noexcept_ThrowingMove,
            );
            __v.assume_init()
        }
    }
}
pub unsafe fn test_8() {
    let mut moved_from: p11_move_if_noexcept_NoexceptMove = {
        let mut __v = ::std::mem::MaybeUninit::<p11_move_if_noexcept_NoexceptMove>::uninit();
        p11_move_if_noexcept_NoexceptMove::new(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    };
    let mut moved: p11_move_if_noexcept_NoexceptMove = {
        let mut __v = ::std::mem::MaybeUninit::<p11_move_if_noexcept_NoexceptMove>::uninit();
        p11_move_if_noexcept_NoexceptMove::move_from(&mut *__v.as_mut_ptr(), { &mut moved_from });
        __v.assume_init()
    };
    assert!(((moved.value) == (1)) && ((moved_from.value) == (0)));
    let mut copied_from: p11_move_if_noexcept_ThrowingMove = {
        let mut __v = ::std::mem::MaybeUninit::<p11_move_if_noexcept_ThrowingMove>::uninit();
        p11_move_if_noexcept_ThrowingMove::new(&mut *__v.as_mut_ptr(), { 2 });
        __v.assume_init()
    };
    let mut copied: p11_move_if_noexcept_ThrowingMove = {
        let mut __v = ::std::mem::MaybeUninit::<p11_move_if_noexcept_ThrowingMove>::uninit();
        p11_move_if_noexcept_ThrowingMove::copy_from(&mut *__v.as_mut_ptr(), { &copied_from });
        __v.assume_init()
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
