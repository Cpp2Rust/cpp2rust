extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct S {
    pub a: i32,
    pub b: bool,
}
impl S {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.a).write(11);
        (&raw mut self.b).write(true);
    }
}
impl DefaultConstructibleUnsafe for S {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            S::construct(&mut *self);
        }
    }
}
impl Default for S {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: S = <S>::zero_init();
                S::construct(&mut __v);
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Declared {
    pub v: i32,
}
impl Declared {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct Holder {
    pub items: [S; 2],
}
impl Holder {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.items).write(std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: S = <S>::zero_init();
            S::construct(&mut __v);
            __v
        }));
    }
}
impl DefaultConstructibleUnsafe for Holder {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Holder::construct_1(&mut *self);
        }
    }
}
pub static mut kInit_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FromStatic {
    pub v: i32,
}
impl FromStatic {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.v).write((*std::cell::LazyCell::force_mut(&mut *&raw mut kInit_0)));
    }
}
impl DefaultConstructibleUnsafe for FromStatic {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            FromStatic::construct_1(&mut *self);
        }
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
    let mut s: S = <S>::zero_init();
    S::construct(&mut s);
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const kInit_0);
}
