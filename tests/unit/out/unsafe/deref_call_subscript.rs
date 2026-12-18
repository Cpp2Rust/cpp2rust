#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut g_0: std::cell::LazyCell<CxxVector<u8>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: CxxVector<u8> = {
            let mut __v: CxxVector<u8> = ZeroInitialization::zero_init();
            Constructor::constructor((&raw mut __v), ((3_usize),));
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut g_0),
            ))
        });
        __static
    }
});
pub unsafe fn get_1() -> LvalueRef<CxxVector<u8>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_0)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (*((CxxVector::element(
        ((get_1()).as_ptr() as *mut CxxVector<u8>).bind_lvalue(),
        (1_usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut u8)) = 4_u8;
    let mut v: Option<Box<CxxVector<u8>>> = Some(Box::from_raw(
        ({
            let __p: *mut CxxVector<u8> = Box::leak(Box::new(<CxxVector<u8>>::zero_init()));
            Constructor::constructor((__p), ((3_usize),));
            __p
        }),
    ));
    let _dtor_v = std::mem::DropGuard::new(&raw mut v, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*((CxxVector::element(
        (((v)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const CxxVector<u8> as *mut CxxVector<u8>
            })
            .bind_lvalue())
        .as_ptr() as *mut CxxVector<u8>)
            .bind_lvalue(),
        (2_usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut u8)) = 5_u8;
    assert!(
        (((*((CxxVector::element(
            ((get_1()).as_ptr() as *mut CxxVector<u8>).bind_lvalue(),
            (1_usize)
        )
        .bind_lvalue())
        .as_ptr() as *mut u8)) as i32)
            == (4))
    );
    assert!(
        (((*((CxxVector::element(
            (((v)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const CxxVector<u8>
                    as *mut CxxVector<u8>)
                .bind_lvalue())
            .as_ptr() as *mut CxxVector<u8>)
                .bind_lvalue(),
            (2_usize)
        )
        .bind_lvalue())
        .as_ptr() as *mut u8)) as i32)
            == (5))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const g_0);
}
