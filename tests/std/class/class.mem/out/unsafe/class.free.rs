#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut allocations_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_allocation_function_is_static_Allocates {}
impl p1_allocation_function_is_static_Allocates {
    pub unsafe fn operator_new(mut size: usize) -> *mut ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0)).prefix_inc();
        return c_malloc(size);
    }
    pub unsafe fn operator_new_arr(mut size: usize) -> *mut ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0)) += 10;
        return c_malloc(size);
    }
}
pub unsafe fn test_1() {
    let mut one: *mut i32 =
        (p1_allocation_function_is_static_Allocates::operator_new(::std::mem::size_of::<i32>())
            as *mut i32);
    (*one) = 7;
    assert!(((*one) == (7)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0)) == (1)));
    c_free((one as *mut ::libc::c_void));
    let mut many: *mut i32 = (p1_allocation_function_is_static_Allocates::operator_new_arr(
        (::std::mem::size_of::<i32>() as usize).wrapping_mul(2_usize),
    ) as *mut i32);
    (*many.offset((0) as isize)) = 1;
    (*many.offset((1) as isize)) = 2;
    assert!((((*many.offset((0) as isize)) + (*many.offset((1) as isize))) == (3)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0)) == (11)));
    c_free((many as *mut ::libc::c_void));
}
pub static mut deallocations_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut deallocations_2,
            ))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_deallocation_function_is_static_Deallocates {}
impl p3_deallocation_function_is_static_Deallocates {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_2)).prefix_inc();
        c_free(ptr);
    }
    pub unsafe fn operator_delete_arr(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_2)) += 10;
        c_free(ptr);
    }
}
pub unsafe fn test_3() {
    let mut one: *mut i32 = ((c_malloc(::std::mem::size_of::<i32>())) as *mut i32);
    p3_deallocation_function_is_static_Deallocates::operator_delete((one as *mut ::libc::c_void));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_2)) == (1)));
    let mut many: *mut i32 =
        ((c_malloc((::std::mem::size_of::<i32>() as usize).wrapping_mul(2_usize))) as *mut i32);
    p3_deallocation_function_is_static_Deallocates::operator_delete_arr(
        (many as *mut ::libc::c_void),
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut deallocations_2)) == (11)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_3();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const allocations_0);
    std::cell::LazyCell::force(&*&raw const deallocations_2);
}
