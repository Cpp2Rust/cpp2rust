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
pub unsafe fn inc_0(mut p: *mut i32) {
    (*p) += 1;
}
pub unsafe fn add_1(mut p: *mut i32, mut n: i32) {
    (*p) += n;
}
pub unsafe fn twice_2(mut n: i32) -> i32 {
    return ((n) * (2));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Access_S_ {}
impl Access_S_ {
    pub unsafe fn get_1(self: LvalueRef<Self>, mut p: *mut S) -> i32 {
        let this = (self.as_ptr() as *mut Access_S_);
        return (*p).base;
    }
    pub unsafe fn get_2(self: LvalueRef<Self>, mut p: *const S) -> i32 {
        let this = (self.as_ptr() as *mut Access_S_);
        return (((*p).base) + (1));
    }
    pub unsafe fn ref_3(self: LvalueRef<Self>, r: LvalueRef<S>) -> i32 {
        let this = (self.as_ptr() as *mut Access_S_);
        let r = (r.as_ptr() as *mut S);
        return (((*r).base) + (2));
    }
    pub unsafe fn ref_4(self: LvalueRef<Self>, r: LvalueRef<Const<S>>) -> i32 {
        let this = (self.as_ptr() as *mut Access_S_);
        let r = (r.as_ptr() as *const S);
        return (((*r).base) + (3));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub base: i32,
}
impl S {
    pub unsafe fn plain_4(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (((*this).base) + (x));
    }
    pub unsafe fn plain_5(self: LvalueRef<Const<Self>>, mut x: i64) -> i32 {
        let this = (self.as_ptr() as *const S);
        return ((((*this).base) + (x as i32)) + (1));
    }
    pub unsafe fn take_6(self: LvalueRef<Const<Self>>, x: LvalueRef<i32>) -> i32 {
        let this = (self.as_ptr() as *const S);
        let x = (x.as_ptr() as *mut i32);
        return ((((*this).base) + (*x)) + (1));
    }
    pub unsafe fn take_7(self: LvalueRef<Const<Self>>, x: RvalueRef<i32>) -> i32 {
        let this = (self.as_ptr() as *const S);
        let x = (x.as_ptr() as *mut i32);
        return ((((*this).base) + (*x)) + (2));
    }
    pub unsafe fn pick_8(self: LvalueRef<Const<Self>>, p: ParameterObject<(i32, i32)>) -> i32 {
        let p = (p.as_ptr() as *mut (i32, i32));
        let this = (self.as_ptr() as *const S);
        return (((*this).base) + ((*p).0));
    }
    pub unsafe fn pick_9(self: LvalueRef<Const<Self>>, p: ParameterObject<(i32, i64)>) -> i32 {
        let p = (p.as_ptr() as *mut (i32, i64));
        let this = (self.as_ptr() as *const S);
        return (((*this).base) + (((*p).1) as i32));
    }
    pub unsafe fn apply_10(
        self: LvalueRef<Const<Self>>,
        mut f: Option<unsafe fn(*mut i32)>,
        mut x: i32,
    ) -> i32 {
        let this = (self.as_ptr() as *const S);
        (f).unwrap()((&mut x as *mut i32));
        return (((*this).base) + (x));
    }
    pub unsafe fn apply_11(
        self: LvalueRef<Const<Self>>,
        mut f: Option<unsafe fn(*mut i32, i32)>,
        mut x: i32,
    ) -> i32 {
        let this = (self.as_ptr() as *const S);
        (f).unwrap()((&mut x as *mut i32), 10);
        return (((*this).base) + (x));
    }
    pub unsafe fn apply_12(
        self: LvalueRef<Const<Self>>,
        mut f: Option<unsafe fn(i32) -> i32>,
        mut x: i32,
    ) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (((*this).base) + ((f).unwrap()(x)));
    }
    pub unsafe fn combine_13(
        self: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<(i32, i64)>>,
        mut f: Option<unsafe fn(i32) -> i32>,
        mut q: *const i32,
        mut n: u64,
    ) -> i32 {
        let this = (self.as_ptr() as *const S);
        let p = (p.as_ptr() as *const (i32, i64));
        return (((((*this).base) + (((*p).1) as i32)) + ((f).unwrap()((*q)))) + (n as i32));
    }
    pub unsafe fn combine_14(
        self: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<(i32, i32)>>,
        mut f: Option<unsafe fn(*mut i32, i32)>,
        mut q: *mut i32,
        mut n: u64,
    ) -> i32 {
        let this = (self.as_ptr() as *const S);
        let p = (p.as_ptr() as *const (i32, i32));
        (f).unwrap()(q, (n as i32));
        return ((((*this).base) + ((*p).0)) + (*q));
    }
    pub unsafe fn width_1_char(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (((*this).base) + ((x) * (::std::mem::size_of::<libc::c_char>() as i32)));
    }
    pub unsafe fn width_1_int(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (((*this).base) + ((x) * (::std::mem::size_of::<i32>() as i32)));
    }
    pub unsafe fn scale_2_2(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (((*this).base) + ((x) * (2)));
    }
    pub unsafe fn scale_2_3(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (((*this).base) + ((x) * (3)));
    }
    pub unsafe fn count_3(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return ((((*this).base) + (x)) + (0 as i32));
    }
    pub unsafe fn count_3_int_long(self: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return ((((*this).base) + (x)) + (2 as i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Box_ {
    pub v: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { base: 100 };
    assert!((((&raw const s).bind_lvalue_const().width_1_char(3,)) == (103)));
    assert!((((&raw const s).bind_lvalue_const().width_1_int(3,)) == (112)));
    assert!((((&raw const s).bind_lvalue_const().scale_2_2(5,)) == (110)));
    assert!((((&raw const s).bind_lvalue_const().scale_2_3(5,)) == (115)));
    assert!((((&raw const s).bind_lvalue_const().count_3(1,)) == (101)));
    assert!((((&raw const s).bind_lvalue_const().count_3_int_long(1,)) == (103)));
    assert!((((&raw const s).bind_lvalue_const().plain_4(1,)) == (101)));
    assert!((((&raw const s).bind_lvalue_const().plain_5(1_i64,)) == (102)));
    let mut y: i32 = 1;
    assert!(
        (((&raw const s)
            .bind_lvalue_const()
            .take_6(LvalueRef::bind(&mut y),))
            == (102))
    );
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_0 = 5);
                (&raw const s)
                    .bind_lvalue_const()
                    .take_7(RvalueRef::bind(&mut __tmp_0))
            }) == (107))
        )
    };
    {
        temporary!(__tmp_1: (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_1 = ((1), (2)));
                (&raw const s)
                    .bind_lvalue_const()
                    .pick_8(ParameterObject::bind(&mut __tmp_1))
            }) == (101))
        )
    };
    {
        temporary!(__tmp_2: (i32, i64) = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_2 = ((1), (2_i64)));
                (&raw const s)
                    .bind_lvalue_const()
                    .pick_9(ParameterObject::bind(&mut __tmp_2))
            }) == (102))
        )
    };
    assert!((((&raw const s).bind_lvalue_const().apply_10(Some(inc_0), 1,)) == (102)));
    assert!((((&raw const s).bind_lvalue_const().apply_11(Some(add_1), 1,)) == (111)));
    assert!(
        (((&raw const s)
            .bind_lvalue_const()
            .apply_12(Some(twice_2), 3,))
            == (106))
    );
    let c: i32 = 3;
    {
        temporary!(__tmp_3: (i32, i64) = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_3 = ((1), (2_i64)));
                (&raw const s).bind_lvalue_const().combine_13(
                    LvalueRef::bind(&mut __tmp_3),
                    Some(twice_2),
                    (&c as *const i32),
                    4_u64,
                )
            }) == (112))
        )
    };
    let mut z: i32 = 1;
    {
        temporary!(__tmp_4: (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_4 = ((1), (2)));
                (&raw const s).bind_lvalue_const().combine_14(
                    LvalueRef::bind(&mut __tmp_4),
                    Some(add_1),
                    (&mut z as *mut i32),
                    5_u64,
                )
            }) == (107))
        )
    };
    assert!(((z) == (6)));
    let mut a: Access_S_ = <Access_S_>::default();
    let mut cs: *const S = (&mut s as *mut S).cast_const();
    let cr: *const S = &s;
    assert!((((&raw mut a).bind_lvalue().get_1((&mut s as *mut S),)) == (100)));
    assert!((((&raw mut a).bind_lvalue().get_2(cs,)) == (101)));
    assert!((((&raw mut a).bind_lvalue().ref_3(LvalueRef::bind(&mut s),)) == (102)));
    assert!((((&raw mut a).bind_lvalue().ref_4(LvalueRef::bind(cr),)) == (103)));
    let mut b: Box_ = Box_ { v: 4 };
    assert!(((b.v) == (4)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
