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
    pub v: i32,
    pub name: *const libc::c_char,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer {
    pub p1: *mut i32,
    pub p2: *const i32,
    pub arr: [*mut i32; 3],
    pub cp: *const libc::c_char,
    pub pp: *mut *mut i32,
    pub inner: Inner,
    pub x: i32,
    pub fn_: Option<unsafe fn(i32) -> i32>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Foo {
    pub s1: *const libc::c_char,
    pub s2: *const libc::c_char,
    pub fn1: Option<unsafe fn(i32) -> i32>,
    pub fn2: Option<unsafe fn(i32) -> i32>,
    pub n: i32,
}
pub static mut static_fn_0: std::cell::LazyCell<Option<unsafe fn(i32) -> i32>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Option<unsafe fn(i32) -> i32> = None;
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut static_fn_0))
            });
            __static
        }
    });
pub static mut static_outer_1: std::cell::LazyCell<Outer> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Outer = <Outer>::default();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut static_outer_1,
            ))
        });
        __static
    }
});
pub static mut static_inner_array_2: std::cell::LazyCell<[Inner; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: [Inner; 2] = [<Inner>::default(); 2];
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut static_inner_array_2,
                ))
            });
            __static
        }
    });
pub static mut static_foo_3: std::cell::LazyCell<Foo> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Foo = Foo {
            s1: c"hello".as_ptr(),
            s2: std::ptr::null(),
            fn1: None,
            fn2: None,
            n: 42,
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut static_foo_3))
        });
        __static
    }
});
pub static mut static_foo_array_4: std::cell::LazyCell<[Foo; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: [Foo; 2] = [
                Foo {
                    s1: c"first".as_ptr(),
                    s2: std::ptr::null(),
                    fn1: None,
                    fn2: None,
                    n: 1,
                },
                Foo {
                    s1: c"second".as_ptr(),
                    s2: std::ptr::null(),
                    fn1: None,
                    fn2: None,
                    n: 2,
                },
            ];
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut static_foo_array_4,
                ))
            });
            __static
        }
    });
pub unsafe fn check_local_static_5() {
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut local_outer_6)).p1).is_null());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut local_outer_6)).fn_).is_none());
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut local_fn_7)).is_none());
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut local_p_8)).is_null());
}
static mut local_outer_6: std::cell::LazyCell<Outer> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Outer = <Outer>::default();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut local_outer_6))
        });
        __static
    }
});
static mut local_fn_7: std::cell::LazyCell<Option<unsafe fn(i32) -> i32>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Option<unsafe fn(i32) -> i32> = None;
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut local_fn_7))
            });
            __static
        }
    });
static mut local_p_8: std::cell::LazyCell<*mut i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: *mut i32 = std::ptr::null_mut();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut local_p_8))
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
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut static_fn_0)).is_none());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut static_outer_1)).p1).is_null());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut static_outer_1)).p2).is_null());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut static_outer_1)).cp).is_null());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut static_outer_1)).pp).is_null());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut static_outer_1)).fn_).is_none());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                assert!(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut static_outer_1)).arr
                        [(i) as usize])
                        .is_null()
                );
            }
            i.prefix_inc();
        }
    }
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut static_outer_1))
            .inner
            .name)
            .is_null()
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                assert!(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut static_inner_array_2))
                        [(i) as usize]
                        .name)
                        .is_null()
                );
            }
            i.prefix_inc();
        }
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut static_foo_3)).s2).is_null());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut static_foo_3)).fn1).is_none());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut static_foo_3)).fn2).is_none());
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut static_foo_3)).n) == (42)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                assert!(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut static_foo_array_4))
                        [(i) as usize]
                        .s2)
                        .is_null()
                );
                assert!(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut static_foo_array_4))
                        [(i) as usize]
                        .fn1)
                        .is_none()
                );
                assert!(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut static_foo_array_4))
                        [(i) as usize]
                        .fn2)
                        .is_none()
                );
            }
            i.prefix_inc();
        }
    }
    check_local_static_5();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const static_fn_0);
    std::cell::LazyCell::force(&*&raw const static_outer_1);
    std::cell::LazyCell::force(&*&raw const static_inner_array_2);
    std::cell::LazyCell::force(&*&raw const static_foo_3);
    std::cell::LazyCell::force(&*&raw const static_foo_array_4);
}
