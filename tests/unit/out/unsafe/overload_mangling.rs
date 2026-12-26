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
pub struct Access_S_ {
    __empty: u8,
}
impl Access_S_ {
    pub unsafe fn get_1(this: LvalueRef<Self>, mut p: *mut S) -> i32 {
        let this = (this.as_ptr() as *mut Access_S_);
        return (*p).base;
    }
    pub unsafe fn get_2(this: LvalueRef<Self>, mut p: *const S) -> i32 {
        let this = (this.as_ptr() as *mut Access_S_);
        return (((*p).base) + (1));
    }
    pub unsafe fn ref_3(this: LvalueRef<Self>, r: LvalueRef<S>) -> i32 {
        let this = (this.as_ptr() as *mut Access_S_);
        let r = (r.as_ptr() as *mut S);
        return (((*r).base) + (2));
    }
    pub unsafe fn ref_4(this: LvalueRef<Self>, r: LvalueRef<Const<S>>) -> i32 {
        let this = (this.as_ptr() as *mut Access_S_);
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
    pub unsafe fn plain_4(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (((*this).base) + (x));
    }
    pub unsafe fn plain_5(this: LvalueRef<Const<Self>>, mut x: i64) -> i32 {
        let this = (this.as_ptr() as *const S);
        return ((((*this).base) + (x as i32)) + (1));
    }
    pub unsafe fn take_6(this: LvalueRef<Const<Self>>, x: LvalueRef<i32>) -> i32 {
        let this = (this.as_ptr() as *const S);
        let x = (x.as_ptr() as *mut i32);
        return ((((*this).base) + (*x)) + (1));
    }
    pub unsafe fn take_7(this: LvalueRef<Const<Self>>, x: RvalueRef<i32>) -> i32 {
        let this = (this.as_ptr() as *const S);
        let x = (x.as_ptr() as *mut i32);
        return ((((*this).base) + (*x)) + (2));
    }
    pub unsafe fn pick_8(this: LvalueRef<Const<Self>>, p: ParameterObject<(i32, i32)>) -> i32 {
        let p = (p.as_ptr() as *mut (i32, i32));
        let this = (this.as_ptr() as *const S);
        return (((*this).base)
            + (*(((&raw const (*(p as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
                as *mut i32)));
    }
    pub unsafe fn pick_9(this: LvalueRef<Const<Self>>, p: ParameterObject<(i32, i64)>) -> i32 {
        let p = (p.as_ptr() as *mut (i32, i64));
        let this = (this.as_ptr() as *const S);
        return (((*this).base)
            + ((*(((&raw const (*(p as *const (i32, i64))).1).bind_lvalue_const()).as_ptr()
                as *mut i64)) as i32));
    }
    pub unsafe fn apply_10(
        this: LvalueRef<Const<Self>>,
        mut f: Option<unsafe fn(*mut i32)>,
        mut x: i32,
    ) -> i32 {
        let this = (this.as_ptr() as *const S);
        (f).unwrap()((&mut x as *mut i32));
        return (((*this).base) + (x));
    }
    pub unsafe fn apply_11(
        this: LvalueRef<Const<Self>>,
        mut f: Option<unsafe fn(*mut i32, i32)>,
        mut x: i32,
    ) -> i32 {
        let this = (this.as_ptr() as *const S);
        (f).unwrap()((&mut x as *mut i32), 10);
        return (((*this).base) + (x));
    }
    pub unsafe fn apply_12(
        this: LvalueRef<Const<Self>>,
        mut f: Option<unsafe fn(i32) -> i32>,
        mut x: i32,
    ) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (((*this).base) + ((f).unwrap()(x)));
    }
    pub unsafe fn combine_13(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<(i32, i64)>>,
        mut f: Option<unsafe fn(i32) -> i32>,
        mut q: *const i32,
        mut n: u64,
    ) -> i32 {
        let this = (this.as_ptr() as *const S);
        let p = (p.as_ptr() as *const (i32, i64));
        return (((((*this).base)
            + ((*(((&raw const (*(p as *const (i32, i64))).1).bind_lvalue_const()).as_ptr()
                as *const i64)) as i32))
            + ((f).unwrap()((*q))))
            + (n as i32));
    }
    pub unsafe fn combine_14(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<(i32, i32)>>,
        mut f: Option<unsafe fn(*mut i32, i32)>,
        mut q: *mut i32,
        mut n: u64,
    ) -> i32 {
        let this = (this.as_ptr() as *const S);
        let p = (p.as_ptr() as *const (i32, i32));
        (f).unwrap()(q, (n as i32));
        return ((((*this).base)
            + (*(((&raw const (*(p as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
                as *const i32)))
            + (*q));
    }
    pub unsafe fn width_1_char(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (((*this).base) + ((x) * (::std::mem::size_of::<libc::c_char>() as i32)));
    }
    pub unsafe fn width_1_int(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (((*this).base) + ((x) * (::std::mem::size_of::<i32>() as i32)));
    }
    pub unsafe fn scale_2_2(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (((*this).base) + ((x) * (2)));
    }
    pub unsafe fn scale_2_3(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (((*this).base) + ((x) * (3)));
    }
    pub unsafe fn count_3(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *const S);
        return ((((*this).base) + (x)) + (0 as i32));
    }
    pub unsafe fn count_3_int_long(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *const S);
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
    assert!(((S::width_1_char(LvalueRef::bind(&raw const s), 3,)) == (103)));
    assert!(((S::width_1_int(LvalueRef::bind(&raw const s), 3,)) == (112)));
    assert!(((S::scale_2_2(LvalueRef::bind(&raw const s), 5,)) == (110)));
    assert!(((S::scale_2_3(LvalueRef::bind(&raw const s), 5,)) == (115)));
    assert!(((S::count_3(LvalueRef::bind(&raw const s), 1,)) == (101)));
    assert!(((S::count_3_int_long(LvalueRef::bind(&raw const s), 1,)) == (103)));
    assert!(((S::plain_4(LvalueRef::bind(&raw const s), 1,)) == (101)));
    assert!(((S::plain_5(LvalueRef::bind(&raw const s), 1_i64,)) == (102)));
    let mut y: i32 = 1;
    assert!(((S::take_6(LvalueRef::bind(&raw const s), LvalueRef::bind(&mut y),)) == (102)));
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_0 = 5);
                S::take_7(LvalueRef::bind(&raw const s), RvalueRef::bind(&mut __tmp_0))
            }) == (107))
        )
    };
    {
        temporary!(__tmp_1: (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_1 = ((1), (2)));
                S::pick_8(
                    LvalueRef::bind(&raw const s),
                    ParameterObject::bind(&mut __tmp_1),
                )
            }) == (101))
        )
    };
    {
        temporary!(__tmp_2: (i32, i64) = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_2 = ((1), (2_i64)));
                S::pick_9(
                    LvalueRef::bind(&raw const s),
                    ParameterObject::bind(&mut __tmp_2),
                )
            }) == (102))
        )
    };
    assert!(
        ((S::apply_10(
            LvalueRef::bind(&raw const s),
            Some(inc_0 as unsafe fn(*mut i32)),
            1,
        )) == (102))
    );
    assert!(
        ((S::apply_11(
            LvalueRef::bind(&raw const s),
            Some(add_1 as unsafe fn(*mut i32, i32)),
            1,
        )) == (111))
    );
    assert!(
        ((S::apply_12(
            LvalueRef::bind(&raw const s),
            Some(twice_2 as unsafe fn(i32) -> i32),
            3,
        )) == (106))
    );
    let c: i32 = 3;
    {
        temporary!(__tmp_3: (i32, i64) = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_3 = ((1), (2_i64)));
                S::combine_13(
                    LvalueRef::bind(&raw const s),
                    LvalueRef::bind(&mut __tmp_3),
                    Some(twice_2 as unsafe fn(i32) -> i32),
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
                S::combine_14(
                    LvalueRef::bind(&raw const s),
                    LvalueRef::bind(&mut __tmp_4),
                    Some(add_1 as unsafe fn(*mut i32, i32)),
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
    assert!(((Access_S_::get_1(LvalueRef::bind(&raw mut a), (&mut s as *mut S),)) == (100)));
    assert!(((Access_S_::get_2(LvalueRef::bind(&raw mut a), cs,)) == (101)));
    assert!(((Access_S_::ref_3(LvalueRef::bind(&raw mut a), LvalueRef::bind(&mut s),)) == (102)));
    assert!(((Access_S_::ref_4(LvalueRef::bind(&raw mut a), LvalueRef::bind(cr),)) == (103)));
    let mut b: Box_ = Box_ { v: 4 };
    assert!(((b.v) == (4)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
