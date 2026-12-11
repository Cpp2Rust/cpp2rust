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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Cpp17Allocator)]
#[value_type(i32)]
#[is_always_equal]
pub struct p8_max_size_default_Alloc_int_ {}
impl p8_max_size_default_Alloc_int_ {
    pub unsafe fn allocate(this: *mut Self, mut n: usize) -> *mut i32 {
        return {
            temporary!(__tmp_0: CxxAllocator<i32> = ZeroInitialization::zero_init());
            <CxxAllocator<i32> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_0 = CxxAllocator::zero_init())).bind_lvalue(),
                n,
            )
            .as_ptr()
        };
    }
    pub unsafe fn deallocate(this: *mut Self, mut p: *mut i32, mut n: usize) {
        <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
            (&mut (CxxAllocator::zero_init())).bind_lvalue(),
            Pointer::bind(p),
            n,
        );
    }
}
pub unsafe fn test_0() {
    let mut a: p8_max_size_default_Alloc_int_ = <p8_max_size_default_Alloc_int_>::default();
    let mut n: <p8_max_size_default_Alloc_int_ as AllocatorTraits>::SizeType =
        <p8_max_size_default_Alloc_int_>::max_size((&mut a).bind_lvalue_const());
    assert!(
        ((n) == ((<u64>::MAX as u64).wrapping_div((::std::mem::size_of::<i32>() as u64))
            as <p8_max_size_default_Alloc_int_ as AllocatorTraits>::SizeType))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Cpp17Allocator)]
#[value_type(i32)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
pub struct p9_select_on_container_copy_construction_default_Alloc_int_ {
    pub id: i32,
}
impl p9_select_on_container_copy_construction_default_Alloc_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut id: i32) {
        (&raw mut (*this).id).write(id);
    }
    pub unsafe fn allocate(this: *mut Self, mut n: usize) -> *mut i32 {
        return {
            temporary!(__tmp_1: CxxAllocator<i32> = ZeroInitialization::zero_init());
            <CxxAllocator<i32> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_1 = CxxAllocator::zero_init())).bind_lvalue(),
                n,
            )
            .as_ptr()
        };
    }
    pub unsafe fn deallocate(this: *mut Self, mut p: *mut i32, mut n: usize) {
        <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
            (&mut (CxxAllocator::zero_init())).bind_lvalue(),
            Pointer::bind(p),
            n,
        );
    }
}
impl Default for p9_select_on_container_copy_construction_default_Alloc_int_ {
    fn default() -> Self {
        unsafe { p9_select_on_container_copy_construction_default_Alloc_int_ { id: 0 } }
    }
}
pub unsafe fn test_1() {
    object!(
        a,
        p9_select_on_container_copy_construction_default_Alloc_int_::constructor_2(7)
    );
    object!(
        b,
        (p9_select_on_container_copy_construction_default_Alloc_int_),
        |b| {
            <p9_select_on_container_copy_construction_default_Alloc_int_ >::select_on_container_copy_construction((b), (& mut a ).bind_lvalue_const())
        }
    );
    assert!(((b.id) == (7)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
