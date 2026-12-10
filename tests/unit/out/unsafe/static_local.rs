#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut kX1_4)) += 1;
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut kX1_4))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut kX2_5)))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut static_i_1)));
}
static mut static_i_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut static_i_1))
        });
        __static
    }
});
static mut static_f_2: std::cell::LazyCell<f32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = 0_f32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut static_f_2))
        });
        __static
    }
});
static mut static_b_3: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = false;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut static_b_3))
        });
        __static
    }
});
static mut kX1_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = 1;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut kX1_4))
        });
        __static
    }
});
static mut kX2_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = 2;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut kX2_5))
        });
        __static
    }
});
pub unsafe fn from_local_class_6() -> i32 {
    return {
        temporary!(__tmp_0: S_8 );
        temporary!(__tmp_1: S_8 );
        ((S_8::get(
            &(*{
                temporary!(__tmp_0 = <S_8>::default());
                &mut __tmp_0
            }),
        )) + (S_8::get(
            &(*{
                temporary!(__tmp_1 = <S_8>::default());
                &mut __tmp_1
            }),
        )))
    };
}
static mut x_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = 3;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut x_7))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S_8 {}
impl S_8 {
    pub unsafe fn get(this: *const Self) -> i32 {
        return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut x_7)).prefix_inc());
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((((foo_0()) + (foo_0())) + (foo_0())) == (15)));
    assert!(((from_local_class_6()) == (9)));
    assert!(((from_local_class_6()) == (13)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
