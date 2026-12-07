#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn unused_param_0(mut x: i32) {}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct NonTrivial {
    pub data: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl NonTrivial {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for NonTrivial {
    fn default() -> Self {
        unsafe {
            NonTrivial {
                data: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
pub unsafe fn unused_ref_param_1(x: *const NonTrivial) {}
pub unsafe fn unused_ptr_param_2(mut p: *const NonTrivial) {}
pub static mut side_effect_counter_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn bump_and_return_4() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)).prefix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Holder {
    pub field: i32,
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
pub struct NonCopyable {
    pub value: Option<Box<i32>>,
}
impl NonCopyable {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for NonCopyable {
    fn default() -> Self {
        unsafe { NonCopyable { value: None } }
    }
}
pub unsafe fn unused_noncopyable_param_5(x: *const NonCopyable) {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    unused_param_0(42);
    let mut y: i32 = 5;
    let mut z: i32 = {
        7
    };
    assert!(((z) == (7)));
    let mut counter: i32 = 0;
    let mut w: i32 = {
        {
            counter = 3
        };
        counter
    };
    assert!(((w) == (3)));
    assert!(((counter) == (3)));
    &(bump_and_return_4());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)) == (1)));
    let mut v: i32 = {
        &(bump_and_return_4());
        99
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)) == (2)));
    assert!(((v) == (99)));
    ();
    ();
    let mut err: i32 = 0;
    (&(err = 42));
    assert!(((err) == (42)));
    let mut chosen: i32 = {
        &(err = 7);
        123
    };
    assert!(((err) == (7)));
    assert!(((chosen) == (123)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)) == (2)));
    let mut storage: i32 = 11;
    let mut p: *mut i32 = (&mut storage as *mut i32);
    let mut arr: [i32; 3] = [1, 2, 3];
    let mut h: Holder = Holder { field: 17 };
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    let mut nt: NonTrivial = <NonTrivial>::default();
    unused_ref_param_1(&nt);
    unused_ptr_param_2((&mut nt as *mut NonTrivial).cast_const());
    let mut g: NonCopyable = NonCopyable {
        value: Some(Box::new(9)),
    };
    ();
    unused_noncopyable_param_5(&g);
    assert!(
        ((*g.value
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (9))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const side_effect_counter_3);
}
