#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn more_refs_0(mut x1: i32, mut x2: i32, r1: *mut i32, r2: *const i32) {
    let rx1: *const i32 = &x1;
    let rx2: *mut i32 = &mut x2;
    let mut pr1: *const i32 = (r1).cast_const();
    let mut pr2: *const i32 = (r2);
    let rpr1: *const i32 = &(*pr1);
    let rpr2: *const i32 = &(*pr2);
    let r: *const i32 = r1;
    (*rx2) += ((((((((1) + (*rx1)) + (*rx2)) + (*pr1)) + (*pr2)) + (*rpr1)) + (*rpr2)) + (*r));
    (*r1) = (*rx2);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Val {
    pub x: i32,
}
pub unsafe fn sum_1(mut a: Val, mut b: Val) -> i32 {
    return ((a.x) + (b.x));
}
pub static mut stored_2: std::cell::LazyCell<*mut i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: *mut i32 = std::ptr::null_mut();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut stored_2))
        });
        __static
    }
});
pub unsafe fn store_3(mut v: i32) {
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut stored_2))) = ((v) + (1));
}
pub unsafe fn twice_4(a: *mut i32, mut b: i32) -> i32 {
    (*a) = ((b) * (2));
    return (*a);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x1: i32 = 1;
    let x2: i32 = 2;
    more_refs_0(3, 4, &mut x1, &x2);
    assert!((((x1) + (x2)) == (21)));
    let mut v: Val = Val { x: 5 };
    let mut acc: i32 = ({
        let _a: Val = v;
        let _b: Val = v;
        sum_1(_a, _b)
    });
    acc += ({
        let _a: Val = v;
        let _b: Val = v;
        sum_1(_a, _b)
    });
    acc += ({
        let _a: Val = v;
        let _b: Val = v;
        sum_1(_a, _b)
    });
    acc += ({
        let _a: Val = v;
        let _b: Val = v;
        sum_1(_a, _b)
    });
    assert!(((acc) == (40)));
    let mut y: i32 = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut stored_2)) = (&mut y as *mut i32);
    store_3(y);
    assert!(((y) == (2)));
    assert!(
        (({
            let _a: *mut i32 = &mut y;
            let _b: i32 = y;
            twice_4(_a, _b)
        }) == (4))
            && ((y) == (4))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const stored_2);
}
