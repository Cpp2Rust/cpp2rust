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
pub struct Inner {
    pub x: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub data: [i32; 3],
    pub inner: Inner,
}
impl S {
    pub unsafe fn operator_index_1(this: LvalueRef<Self>, mut i: i32) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut S);
        return LvalueRef::bind(&mut (*this).data[(i) as usize]);
    }
    pub unsafe fn operator_index_2(
        this: LvalueRef<Const<Self>>,
        mut i: i32,
    ) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const S);
        return LvalueRef::bind(&(*this).data[(i) as usize]);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Self>) -> LvalueRef<Inner> {
        let this = (this.as_ptr() as *mut S);
        return LvalueRef::bind(&mut (*this).inner);
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Self>) -> *mut Inner {
        let this = (this.as_ptr() as *mut S);
        return (&mut (*this).inner as *mut Inner);
    }
    pub unsafe fn operator_addr(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut S);
        return (&mut (*this).data[(0) as usize] as *mut i32);
    }
}
operators!(
    S,
    indirection = |__lhs: LvalueRef<S>| -> LvalueRef<Inner> {
        (LvalueRef::bind(
            &mut (*((S::operator_deref(LvalueRef::bind(&raw mut (*__lhs)))).as_ptr()
                as *mut Inner)),
        ))
    },
);
operators!(
    S,
    class_member_access = |__lhs: LvalueRef<S>| -> *mut Inner {
        S::operator_arrow(LvalueRef::bind(&raw mut (*__lhs)))
    },
);
operators!(
    S,
    address_of =
        |__lhs: LvalueRef<S>| -> *mut i32 { S::operator_addr(LvalueRef::bind(&raw mut (*__lhs)),) },
);
operators!(
    S,
    i32,
    subscripting = |__lhs, __rhs| -> LvalueRef<Const<i32>> {
        (LvalueRef::bind(
            &(*((S::operator_index_2(LvalueRef::bind(&raw const (*__lhs)), (*__rhs))).as_ptr()
                as *const i32)),
        ))
    },
);
operators!(
    S,
    i32,
    subscripting = |__lhs: LvalueRef<S>, __rhs: LvalueRef<Const<i32>>| -> LvalueRef<i32> {
        (LvalueRef::bind(
            &mut (*((S::operator_index_1(LvalueRef::bind(&raw mut (*__lhs)), (*__rhs))).as_ptr()
                as *mut i32)),
        ))
    },
);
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
    assert!(
        ((*((S::operator_index_1(LvalueRef::bind(&raw mut s), 1,)).as_ptr() as *mut i32)) == (2))
    );
    (*((S::operator_index_1(LvalueRef::bind(&raw mut s), 1)).as_ptr() as *mut i32)) = 20;
    assert!(
        ((*((S::operator_index_1(LvalueRef::bind(&raw mut s), 1,)).as_ptr() as *mut i32)) == (20))
    );
    let cs: *const S = &s;
    assert!(
        ((*((S::operator_index_2(LvalueRef::bind(&raw const (*cs)), 2,)).as_ptr() as *const i32))
            == (3))
    );
    assert!(
        (((*((S::operator_deref(LvalueRef::bind(&raw mut s),)).as_ptr() as *mut Inner)).x) == (9))
    );
    (*((S::operator_deref(LvalueRef::bind(&raw mut s))).as_ptr() as *mut Inner)).x = 10;
    assert!((((*S::operator_arrow(LvalueRef::bind(&raw mut s),)).x) == (10)));
    (*S::operator_arrow(LvalueRef::bind(&raw mut s))).x = 11;
    assert!(((s.inner.x) == (11)));
    let mut p: *mut i32 = S::operator_addr(LvalueRef::bind(&raw mut s));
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
