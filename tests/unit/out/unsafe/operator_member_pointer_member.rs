extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Inner {
    pub x: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Table {}
impl Table {
    pub unsafe fn operator_index(mut i: i32) -> *mut i32 {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(i) as usize];
    }
}
pub static mut table_0: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [7, 8, 9] });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct S {
    pub data: [i32; 3],
    pub inner: Inner,
}
impl S {
    pub unsafe fn operator_index_1(this: *mut Self, mut i: i32) -> *mut i32 {
        return &mut (*this).data[(i) as usize];
    }
    pub unsafe fn operator_index_2(this: *const Self, mut i: i32) -> *const i32 {
        return &(*this).data[(i) as usize];
    }
    pub unsafe fn operator_deref(this: *mut Self) -> *mut Inner {
        return &mut (*this).inner;
    }
    pub unsafe fn operator_arrow(this: *mut Self) -> *mut Inner {
        return (&mut (*this).inner as *mut Inner);
    }
    pub unsafe fn operator_addr(this: *mut Self) -> *mut i32 {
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
    assert!(((*(unsafe { S::operator_index_1(&raw mut s, 1,) })) == (2)));
    (*(unsafe { S::operator_index_1(&raw mut s, 1) })) = 20;
    assert!(((*(unsafe { S::operator_index_1(&raw mut s, 1,) })) == (20)));
    let cs: *const S = &s;
    assert!(((*(unsafe { S::operator_index_2(&raw const (*cs), 2,) })) == (3)));
    assert!((((*(unsafe { S::operator_deref(&raw mut s,) })).x) == (9)));
    (*(unsafe { S::operator_deref(&raw mut s) })).x = 10;
    assert!((((*(unsafe { S::operator_arrow(&raw mut s,) })).x) == (10)));
    (*(unsafe { S::operator_arrow(&raw mut s) })).x = 11;
    assert!(((s.inner.x) == (11)));
    let mut p: *mut i32 = (unsafe { S::operator_addr(&raw mut s) });
    assert!(((*p) == (1)));
    (*p) = 5;
    assert!(((s.data[(0) as usize]) == (5)));
    let mut t: Table = <Table>::default();
    assert!(((*(unsafe { Table::operator_index(1,) })) == (8)));
    (*(unsafe { Table::operator_index(1) })) = 80;
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(1) as usize]) == (80)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const table_0);
}
