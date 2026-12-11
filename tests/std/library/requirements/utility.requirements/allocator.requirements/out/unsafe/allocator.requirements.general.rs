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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p16_rebind_member_Alloc_std_pair_const_int__int___rebind_std_pair_const_int__int__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Cpp17Allocator)]
#[value_type((i32, i32) )]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct p16_rebind_member_Alloc_std_pair_const_int__int__ {
    pub id: i32,
}
impl p16_rebind_member_Alloc_std_pair_const_int__int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn allocate(this: *mut Self, mut n: usize) -> *mut (i32, i32) {
        return <CxxAllocator<(i32, i32)> as Cpp17Allocator>::allocate(
            (&mut { CxxAllocator::zero_init() }).bind_lvalue(),
            n,
        )
        .as_ptr();
    }
    pub unsafe fn deallocate(this: *mut Self, mut p: *mut (i32, i32), mut n: usize) {
        <CxxAllocator<(i32, i32)> as Cpp17Allocator>::deallocate(
            (&mut { CxxAllocator::zero_init() }).bind_lvalue(),
            Pointer::bind(p),
            n,
        );
    }
}
operators!(
    p16_rebind_member_Alloc_std_pair_const_int__int__,
    is_equal = |__lhs, __rhs| {
        ({
            let _a: *const p16_rebind_member_Alloc_std_pair_const_int__int__ = __lhs;
            operator_eq_0(_a, __rhs)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            let _a: *const p16_rebind_member_Alloc_std_pair_const_int__int__ = __lhs;
            operator_eq_0(_a, __rhs)
        })
    },
);
impl Default for p16_rebind_member_Alloc_std_pair_const_int__int__ {
    fn default() -> Self {
        unsafe { p16_rebind_member_Alloc_std_pair_const_int__int__ { id: 0 } }
    }
}
pub unsafe fn operator_eq_0(
    a: *const p16_rebind_member_Alloc_std_pair_const_int__int__,
    b: *const p16_rebind_member_Alloc_std_pair_const_int__int__,
) -> bool {
    return (((*a).id) == ((*b).id));
}
pub unsafe fn test_1() {
    let mut m: Map<i32, (i32, i32)> = Map::new();
    let mut n: Map<i32, (i32, i32)> = Map::new();
    {
        let mut __tmp_0: i32;
        (*{
            __tmp_0 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_0, || 0_i32))
        }) = 2
    };
    {
        MoveAssignable::move_assign((&mut n).bind_lvalue().as_ptr(), (&mut m).bind_rvalue());
        &mut *(&mut n).bind_lvalue().as_ptr()
    };
    {
        let mut __tmp_1: i32;
        assert!(
            ((*{
                __tmp_1 = 1;
                &raw mut (*n.subscript_move(&mut __tmp_1, || 0_i32))
            }) == (2))
        )
    };
    assert!(((n.len()) == (1_usize)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Cpp17Allocator)]
#[value_type((i32, i32) )]
#[is_always_equal]
pub struct p18_rebind_to_container_node_Alloc_std_pair_const_int__int__ {}
impl p18_rebind_to_container_node_Alloc_std_pair_const_int__int__ {
    pub unsafe fn allocate(this: *mut Self, mut n: usize) -> *mut (i32, i32) {
        return <CxxAllocator<(i32, i32)> as Cpp17Allocator>::allocate(
            (&mut { CxxAllocator::zero_init() }).bind_lvalue(),
            n,
        )
        .as_ptr();
    }
    pub unsafe fn deallocate(this: *mut Self, mut p: *mut (i32, i32), mut n: usize) {
        <CxxAllocator<(i32, i32)> as Cpp17Allocator>::deallocate(
            (&mut { CxxAllocator::zero_init() }).bind_lvalue(),
            Pointer::bind(p),
            n,
        );
    }
}
pub unsafe fn test_2() {
    let mut m: Map<i32, (i32, i32)> = Map::new();
    {
        let mut __tmp_2: i32;
        (*{
            __tmp_2 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_2, || 0_i32))
        }) = 2
    };
    {
        let mut __tmp_3: i32;
        assert!(
            ((*{
                __tmp_3 = 1;
                &raw mut (*m.subscript_move(&mut __tmp_3, || 0_i32))
            }) == (2))
        )
    };
    assert!(((m.len()) == (1_usize)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
