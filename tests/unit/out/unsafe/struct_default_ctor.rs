extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct S {
    pub a: i32,
    pub b: bool,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(11);
        (&raw mut (*this).b).write(true);
    }
}
impl Default for S {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: S = ZeroInitializationUnsafe::zero_init();
                S::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Declared {
    pub v: i32,
}
impl Declared {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Holder {
    pub items: [S; 2],
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).items).write(std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: S = ZeroInitializationUnsafe::zero_init();
            S::constructor_1(&raw mut __v);
            __v
        }));
    }
}
pub static mut kInit_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct FromStatic {
    pub v: i32,
}
impl FromStatic {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write((*std::cell::LazyCell::force_mut(&mut *&raw mut kInit_0)));
    }
}
impl Default for FromStatic {
    fn default() -> Self {
        unsafe {
            FromStatic {
                v: (*std::cell::LazyCell::force_mut(&mut *&raw mut kInit_0)),
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut d: *mut Declared = std::ptr::null_mut();
    assert!((d).is_null());
    object_unsafe!(s, S::constructor_1());
    assert!(((s.a) == (11)));
    assert!(((s.b as i32) == (true as i32)));
    let mut h: *mut Holder =
        libcc2rs::alloc_array_unsafe::<Holder>(1_usize, || <Holder>::default());
    assert!((((*h.offset((0) as isize)).items[(1) as usize].a) == (11)));
    {
        let __p = h;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    let mut fs: *mut FromStatic =
        libcc2rs::alloc_array_unsafe::<FromStatic>(2_usize, || <FromStatic>::default());
    assert!((((*fs.offset((1) as isize)).v) == (3)));
    {
        let __p = fs;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    return 0;
}
impl ConstructorUnsafe<()> for Declared {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unreachable!("Declared::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const kInit_0);
}
