#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    object!(p, (RandomAccessIterator<i32>), |p| (p)
        .write(CxxVector::begin((&mut v).bind_lvalue())));
    let r: *const i32 = &(*CxxVector::element((&mut v).bind_lvalue(), 1_usize));
    (*(({
        let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
            ZeroInitialization::zero_init();
        Indirection::indirection(&raw mut __r, (&mut p).bind_lvalue_const());
        __r
    })
    .as_ptr() as *mut i32)) = (*r);
    assert!(((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
