#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn next_0() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut counter_1)).prefix_inc());
}
static mut counter_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut counter_1))
        });
        __static
    }
});
pub unsafe fn marker_2(mut tag: u8) -> u8 {
    return ((((tag as i32) << (3)) | (2)) as u8);
}
pub static mut signature_3: std::cell::LazyCell<[u8; 3]> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: [u8; 3] = [marker_2(1_u8), 4_u8, (('B' as libc::c_char) as u8)];
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut signature_3))
        });
        __static
    }
});
pub static mut single_4: std::cell::LazyCell<u8> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: u8 = marker_2(2_u8);
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut single_4))
        });
        __static
    }
});
pub static mut from_call_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = next_0();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut from_call_5))
        });
        __static
    }
});
pub static mut depends_on_call_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut from_call_5)) + (1));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut depends_on_call_6,
            ))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
pub struct Ctor {
    pub v: i32,
}
impl Ctor {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(x);
    }
}
impl Default for Ctor {
    fn default() -> Self {
        unsafe { Ctor { v: next_0() } }
    }
}
pub static mut default_ctor_7: std::cell::LazyCell<Ctor> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Ctor = <Ctor>::default();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut default_ctor_7,
            ))
        });
        __static
    }
});
pub static mut arg_ctor_8: std::cell::LazyCell<Ctor> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Ctor = {
            let mut __v: Ctor = ZeroInitialization::zero_init();
            Ctor::constructor_2(&raw mut __v, 7);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut arg_ctor_8))
        });
        __static
    }
});
pub static mut str_9: std::cell::LazyCell<Vec<libc::c_char>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Vec<libc::c_char> = std::slice::from_raw_parts(
                c"abc".as_ptr(),
                (0..).take_while(|&i| *c"abc".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut str_9))
            });
            __static
        }
    });
pub static mut inline_member_11: std::cell::LazyCell<Ctor> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Ctor = {
            let mut __v: Ctor = ZeroInitialization::zero_init();
            Ctor::constructor_2(&raw mut __v, 5);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut inline_member_11,
            ))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder {}
pub static mut member_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = next_0();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut member_10))
        });
        __static
    }
});
pub unsafe fn local_static_12() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut once_13))
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut local_ctor_14)).v));
}
static mut once_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = next_0();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut once_13))
        });
        __static
    }
});
static mut local_ctor_14: std::cell::LazyCell<Ctor> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Ctor = {
            let mut __v: Ctor = ZeroInitialization::zero_init();
            Ctor::constructor_2(&raw mut __v, 3);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut local_ctor_14))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Singleton {
    pub hits: i32,
}
impl Singleton {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn instance() -> *mut Singleton {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut s_15));
    }
}
impl Default for Singleton {
    fn default() -> Self {
        unsafe { Singleton { hits: 0 } }
    }
}
static mut s_15: std::cell::LazyCell<Singleton> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Singleton = <Singleton>::default();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut s_15))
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
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut signature_3))[(0) as usize] as i32)
            == (10))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut signature_3))[(1) as usize] as i32)
            == (4))
    );
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut single_4)) as i32) == (18)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut from_call_5)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut depends_on_call_6)) == (2)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut default_ctor_7)).v) == (2)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut arg_ctor_8)).v) == (7)));
    assert!(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut str_9)) == {
            std::slice::from_raw_parts(
                c"abc".as_ptr(),
                (0..).take_while(|&i| *c"abc".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        }
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut member_10)) == (3)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut inline_member_11)).v) == (5)));
    assert!(((local_static_12()) == (7)));
    assert!(((local_static_12()) == (7)));
    (*Singleton::instance()).hits.postfix_inc();
    (*Singleton::instance()).hits.postfix_inc();
    assert!((((*Singleton::instance()).hits) == (2)));
    assert!(((Singleton::instance()) == (Singleton::instance())));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const signature_3);
    std::cell::LazyCell::force(&*&raw const single_4);
    std::cell::LazyCell::force(&*&raw const from_call_5);
    std::cell::LazyCell::force(&*&raw const depends_on_call_6);
    std::cell::LazyCell::force(&*&raw const default_ctor_7);
    std::cell::LazyCell::force(&*&raw const arg_ctor_8);
    std::cell::LazyCell::force(&*&raw const str_9);
    std::cell::LazyCell::force(&*&raw const inline_member_11);
    std::cell::LazyCell::force(&*&raw const member_10);
}
