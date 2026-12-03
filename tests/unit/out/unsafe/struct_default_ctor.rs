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
pub struct S {
    pub a: i32,
    pub b: bool,
}
impl ConstructibleFromUnsafe<()> for S {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).a).write(11);
        (&raw mut (*this).b).write(true);
    }
}
impl Default for S {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: S = <S>::zero_init();
                <S as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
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
pub struct Holder {
    pub items: [S; 2],
}
impl ConstructibleFromUnsafe<()> for Holder {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).items).write(std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: S = <S>::zero_init();
            <S as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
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
pub struct FromStatic {
    pub v: i32,
}
impl ConstructibleFromUnsafe<()> for FromStatic {
    unsafe fn constructor(this: *mut Self, _: ()) {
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
    object_unsafe!(s, S);
    assert!(((s.a) == (11)));
    assert!(((s.b as i32) == (true as i32)));
    let mut h: *mut Holder = Box::leak(
        (0..1_usize)
            .map(|_| <Holder>::default())
            .collect::<Box<[Holder]>>(),
    )
    .as_mut_ptr();
    assert!((((*h.offset((0) as isize)).items[(1) as usize].a) == (11)));
    {
        let __p = h;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<Holder>(),
            )))
        }
    };
    let mut fs: *mut FromStatic = Box::leak(
        (0..2_usize)
            .map(|_| <FromStatic>::default())
            .collect::<Box<[FromStatic]>>(),
    )
    .as_mut_ptr();
    assert!((((*fs.offset((1) as isize)).v) == (3)));
    {
        let __p = fs;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<FromStatic>(),
            )))
        }
    };
    return 0;
}
impl ConstructibleFromUnsafe<()> for Declared {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unreachable!("Declared::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const kInit_0);
}
