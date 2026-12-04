extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut global_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct S {}
impl DestructibleUnsafe for S {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)).postfix_inc();
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Defaulted {
    #[destroy]
    pub s: S,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Middle {
    #[destroy]
    pub s: S,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Outer {
    #[destroy]
    pub m: Middle,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct ArrayMember {
    #[destroy]
    pub items: [S; 3],
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct EmptyBody {
    pub s: S,
}
impl DestructibleUnsafe for EmptyBody {
    unsafe fn destroy(this: *mut Self) {
        DestructibleUnsafe::destroy(&raw mut (*this).s);
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Templated_char_ {
    pub v: libc::c_char,
}
impl DestructibleUnsafe for Templated_char_ {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) as usize)
                .wrapping_add((::std::mem::size_of::<libc::c_char>() as usize))) as i32;
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Templated_int_ {
    pub v: i32,
}
impl DestructibleUnsafe for Templated_int_ {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) as usize)
                .wrapping_add((::std::mem::size_of::<i32>() as usize))) as i32;
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Copied {
    pub v: i32,
}
impl DestructibleUnsafe for Copied {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)).postfix_inc();
    }
}
pub static mut order_1: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 3] });
pub static mut order_count_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Tagged {
    pub tag: i32,
}
impl DestructibleUnsafe for Tagged {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut order_1))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut order_count_2)).postfix_inc())
                as usize] = (*this).tag;
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Ordered {
    #[destroy]
    pub first: Tagged,
    pub dummy1: i32,
    #[destroy]
    pub second: Tagged,
    pub dummy2: i32,
    #[destroy]
    pub third: Tagged,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut s: S = <S>::default_constructed();
        let _dtor_s = std::mem::DropGuard::new(&raw mut s, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (1)));
    {
        let mut s: S = <S>::default_constructed();
        let _dtor_s = std::mem::DropGuard::new(&raw mut s, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (2)));
    {
        let mut d: Defaulted = <Defaulted>::default_constructed();
        let _dtor_d = std::mem::DropGuard::new(&raw mut d, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (3)));
    {
        let mut o: Outer = <Outer>::default_constructed();
        let _dtor_o = std::mem::DropGuard::new(&raw mut o, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (4)));
    {
        let mut am: ArrayMember = <ArrayMember>::default_constructed();
        let _dtor_am = std::mem::DropGuard::new(&raw mut am, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (7)));
    {
        let mut e: EmptyBody = <EmptyBody>::default_constructed();
        let _dtor_e = std::mem::DropGuard::new(&raw mut e, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (8)));
    {
        let mut tc: Templated_char_ = <Templated_char_>::default_constructed();
        let _dtor_tc = std::mem::DropGuard::new(&raw mut tc, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        let mut ti: Templated_int_ = <Templated_int_>::default_constructed();
        let _dtor_ti = std::mem::DropGuard::new(&raw mut ti, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (13)));
    {
        let mut a: Copied = Copied { v: 5 };
        let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        let mut b: Copied = a.clone();
        let _dtor_b = std::mem::DropGuard::new(&raw mut b, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        assert!(((b.v) == (5)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (15)));
    {
        let mut o: Ordered = Ordered {
            first: Tagged { tag: 1 },
            dummy1: 0,
            second: Tagged { tag: 2 },
            dummy2: 0,
            third: Tagged { tag: 3 },
        };
        let _dtor_o = std::mem::DropGuard::new(&raw mut o, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut order_count_2)) == (3)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_1))[(0) as usize]) == (3)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_1))[(1) as usize]) == (2)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_1))[(2) as usize]) == (1)));
    let mut before: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut global_0));
    {
        let mut cs: S = <S>::default_constructed();
        let _dtor_cs = std::mem::DropGuard::new(&raw mut cs, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == ((before) + (1))));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_0);
    std::cell::LazyCell::force(&*&raw const order_1);
    std::cell::LazyCell::force(&*&raw const order_count_2);
}
