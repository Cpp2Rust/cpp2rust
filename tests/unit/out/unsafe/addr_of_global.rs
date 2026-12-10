#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Inner {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer {
    pub p: *mut Inner,
}
pub static mut alpha_0: std::cell::LazyCell<Inner> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Inner = Inner { value: 1 };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut alpha_0))
        });
        __static
    }
});
pub static mut beta_1: std::cell::LazyCell<Inner> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Inner = Inner { value: 2 };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut beta_1))
        });
        __static
    }
});
pub static mut shared_2: std::cell::LazyCell<Inner> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Inner = Inner { value: 42 };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut shared_2))
        });
        __static
    }
});
pub static mut items_3: std::cell::LazyCell<[*mut Inner; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: [*mut Inner; 2] = [
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut alpha_0)) as *mut Inner),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut beta_1)) as *mut Inner),
            ];
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut items_3))
            });
            __static
        }
    });
pub static mut obj_4: std::cell::LazyCell<Outer> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Outer = Outer {
            p: (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut shared_2)) as *mut Inner),
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut obj_4))
        });
        __static
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(
        (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut items_3))[(0) as usize]).value) == (1))
    );
    assert!(
        (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut items_3))[(1) as usize]).value) == (2))
    );
    assert!((((*(*std::cell::LazyCell::force_mut(&mut *&raw mut obj_4)).p).value) == (42)));
    assert!(
        (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut cache_5))[(0) as usize]).value) == (1))
    );
    assert!(
        (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut cache_5))[(1) as usize]).value) == (2))
    );
    return 0;
}
static mut cache_5: std::cell::LazyCell<[*mut Inner; 2]> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: [*mut Inner; 2] = [
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut alpha_0)) as *mut Inner),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut beta_1)) as *mut Inner),
        ];
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut cache_5))
        });
        __static
    }
});
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const alpha_0);
    std::cell::LazyCell::force(&*&raw const beta_1);
    std::cell::LazyCell::force(&*&raw const shared_2);
    std::cell::LazyCell::force(&*&raw const items_3);
    std::cell::LazyCell::force(&*&raw const obj_4);
}
