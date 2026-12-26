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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Rows {
    pub m: [[i32; 2]; 4],
    pub a: [[i32; 2]; 2],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer {
    pub rows: Rows,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Empty {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct EmptyWithCtor {
    __empty: u8,
}
impl EmptyWithCtor {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for EmptyWithCtor {
    fn default() -> Self {
        unsafe { EmptyWithCtor { __empty: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct EmptyMember {
    pub e: Empty,
    pub x: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 5;
    let mut p1: *const i32 = (&mut x as *mut i32).cast_const();
    let mut p2: *const i32 = (&mut x as *mut i32).cast_const();
    assert!(((p1) == (p2)));
    let mut y: i32 = 5;
    let mut p3: *const i32 = (&mut y as *mut i32).cast_const();
    assert!(((p1) != (p3)));
    let mut arr: [i32; 3] = [1, 2, 3];
    let mut p: *mut i32 = arr.as_mut_ptr();
    assert!(((p) == (arr.as_mut_ptr())));
    assert!(((p.offset((1) as isize)) == (&mut arr[(1) as usize] as *mut i32)));
    assert!(((p.offset((2) as isize)) == (&mut arr[(2) as usize] as *mut i32)));
    let mut val: i32 = 42;
    let mut orig: *mut i32 = (&mut val as *mut i32);
    let mut as_bytes: *mut u8 = (orig as *mut u8);
    let mut back: *mut i32 = (as_bytes as *mut i32);
    assert!(((orig) == (back)));
    let mut arr_bytes: *mut u8 = (arr.as_mut_ptr() as *mut u8);
    let mut arr_back: *mut i32 = (arr_bytes as *mut i32);
    assert!(((arr_back) == (arr.as_mut_ptr())));
    assert!(((arr_back.offset((1) as isize)) == (&mut arr[(1) as usize] as *mut i32)));
    let mut o: Outer = <Outer>::default();
    let mut r: *mut Rows = (&mut o.rows as *mut Rows);
    let mut m2: *mut i32 = (*r).m[(2) as usize].as_mut_ptr();
    let mut a0: *mut i32 = (*r).a[(0) as usize].as_mut_ptr();
    assert!(((m2) != (a0)));
    assert!(((m2) < (a0)));
    let mut vm2: *mut ::libc::c_void = (m2 as *mut ::libc::c_void);
    let mut va0: *mut ::libc::c_void = (a0 as *mut ::libc::c_void);
    assert!(((vm2) != (va0)));
    assert!(((m2) == (&mut (*r).m[(2) as usize][(0) as usize] as *mut i32)));
    assert!(((m2.offset((1) as isize)) == (&mut (*r).m[(2) as usize][(1) as usize] as *mut i32)));
    assert!((((*r).m[(3) as usize].as_mut_ptr().offset((2) as isize)) == (a0)));
    let mut empties: [Empty; 3] = [<Empty>::default(); 3];
    let mut count: i32 = 0;
    {
        let mut e: *mut Empty = empties.as_mut_ptr();
        'loop_: while ((e) < (empties.as_mut_ptr().offset((3) as isize))) {
            'for_body: {
                count.prefix_inc();
            }
            e.prefix_inc();
        }
    }
    assert!(((count) == (3)));
    assert!(((empties.as_mut_ptr().offset((1) as isize)) != (empties.as_mut_ptr())));
    assert!(
        (((((&mut empties[(2) as usize] as *mut Empty) as usize)
            .wrapping_sub(empties.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<Empty>().cast_signed()) as i64)
            == (2_i64))
    );
    let mut with_ctor: [EmptyWithCtor; 2] = [<EmptyWithCtor>::default(); 2];
    assert!(
        ((&mut with_ctor[(0) as usize] as *mut EmptyWithCtor)
            != (&mut with_ctor[(1) as usize] as *mut EmptyWithCtor))
    );
    let mut allocated: *mut Empty = Box::leak(Box::new([<Empty>::default(); 2])).as_mut_ptr();
    assert!(((allocated.offset((1) as isize)) > (allocated)));
    {
        let __p = allocated;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<Empty>(),
            )))
        }
    };
    assert!(
        (((::std::mem::size_of::<Empty>()) == (1_usize))
            && ((::std::mem::size_of::<EmptyMember>()) == (8_usize)))
    );
    let mut member: EmptyMember = EmptyMember {
        e: <Empty>::default(),
        x: 5,
    };
    let mut copy: EmptyMember = member;
    assert!(((copy.x) == (5)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
