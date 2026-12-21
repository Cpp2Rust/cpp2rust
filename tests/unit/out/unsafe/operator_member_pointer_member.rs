#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
pub struct Inner {
    pub x: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Table {}
impl Table {
    pub unsafe fn operator_index(mut i: i32) -> LvalueRef<i32> {
        return LvalueRef::bind(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(i) as usize],
        );
    }
}
pub static mut table_0: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [7, 8, 9] });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub data: [i32; 3],
    pub inner: Inner,
}
impl S {
    pub unsafe fn operator_index_1(self: LvalueRef<Self>, mut i: i32) -> LvalueRef<i32> {
        let this = (self.as_ptr() as *mut S);
        return LvalueRef::bind(&mut (*this).data[(i) as usize]);
    }
    pub unsafe fn operator_index_2(
        self: LvalueRef<Const<Self>>,
        mut i: i32,
    ) -> LvalueRef<Const<i32>> {
        let this = (self.as_ptr() as *const S);
        return LvalueRef::bind(&(*this).data[(i) as usize]);
    }
    pub unsafe fn operator_deref(self: LvalueRef<Self>) -> LvalueRef<Inner> {
        let this = (self.as_ptr() as *mut S);
        return LvalueRef::bind(&mut (*this).inner);
    }
    pub unsafe fn operator_arrow(self: LvalueRef<Self>) -> *mut Inner {
        let this = (self.as_ptr() as *mut S);
        return (&mut (*this).inner as *mut Inner);
    }
    pub unsafe fn operator_addr(self: LvalueRef<Self>) -> *mut i32 {
        let this = (self.as_ptr() as *mut S);
        return (&mut (*this).data[(0) as usize] as *mut i32);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S {
        data: [1, 2, 3],
        inner: Inner { x: 9 },
    };
    assert!(((*(((&raw mut s).bind_lvalue().operator_index_1(1,)).as_ptr() as *mut i32)) == (2)));
    (*(((&raw mut s).bind_lvalue().operator_index_1(1)).as_ptr() as *mut i32)) = 20;
    assert!(((*(((&raw mut s).bind_lvalue().operator_index_1(1,)).as_ptr() as *mut i32)) == (20)));
    let cs: *const S = &s;
    assert!(
        ((*(((&raw const (*cs)).bind_lvalue_const().operator_index_2(2,)).as_ptr() as *const i32))
            == (3))
    );
    assert!((((*(((&raw mut s).bind_lvalue().operator_deref()).as_ptr() as *mut Inner)).x) == (9)));
    (*(((&raw mut s).bind_lvalue().operator_deref()).as_ptr() as *mut Inner)).x = 10;
    assert!((((*(&raw mut s).bind_lvalue().operator_arrow()).x) == (10)));
    (*(&raw mut s).bind_lvalue().operator_arrow()).x = 11;
    assert!(((s.inner.x) == (11)));
    let mut p: *mut i32 = (&raw mut s).bind_lvalue().operator_addr();
    assert!(((*p) == (1)));
    (*p) = 5;
    assert!(((s.data[(0) as usize]) == (5)));
    let mut t: Table = <Table>::default();
    assert!(((*((Table::operator_index(1,)).as_ptr() as *mut i32)) == (8)));
    (*((Table::operator_index(1)).as_ptr() as *mut i32)) = 80;
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(1) as usize]) == (80)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const table_0);
}
