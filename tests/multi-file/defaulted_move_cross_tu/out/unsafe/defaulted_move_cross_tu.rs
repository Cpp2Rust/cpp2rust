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
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct S {
    pub v: CxxVector<i32>,
    pub n: [i32; 2],
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        Constructor::constructor(
            (&raw mut (*this).v),
            ((x as usize), (&mut x).bind_lvalue_const()),
        );
        (&raw mut (*this).n).write([x, ((x) + (1))]);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct T {
    pub v: CxxVector<i32>,
}
impl T {
    pub unsafe fn size(this: *const Self) -> i32 {
        return ((CxxVector::size((&(*this).v).bind_lvalue_const())) as i32);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).v));
    }
}
pub unsafe fn sum_0(s: *const S) -> i32 {
    return ((((CxxVector::size((&(*s).v).bind_lvalue_const())) as i32) + ((*s).n[(0) as usize]))
        + ((*s).n[(1) as usize]));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, S::constructor_1(2));
    assert!(((sum_0(&s,)) == (7)));
    assert!(((shuffle_1(3,)) == (10)));
    object!(t, T, |t| {
        temporary!(__tmp_1: [ i32 ; 2] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        {
            Constructor::constructor(
                (&raw mut (*t).v),
                (({
                    temporary!(
                        __tmp_0 = CxxInitializerList::new(
                            ({
                                temporary!(__tmp_1 = [1, 2,]);
                                &mut __tmp_1
                            } as *const i32),
                            2
                        )
                    );
                    &mut __tmp_0
                })
                .bind_parameter_object(),),
            );
        }
    });
    assert!(((T::size(&raw const t,)) == (2)));
    return 0;
}
impl S {}
impl T {}
pub unsafe fn shuffle_1(mut x: i32) -> i32 {
    object!(a, S::constructor_1(x));
    object!(b, S, |b| <S as MoveConstructible>::move_constructor(
        b,
        RvalueRef::bind(&mut a)
    ));
    assert!(CxxVector::empty((&mut (*&mut a).v).bind_lvalue_const()));
    object!(c, S::constructor_1(1));
    assign!(c = RvalueRef(b));
    assert!(CxxVector::empty((&mut (*&mut b).v).bind_lvalue_const()));
    object!(t, T, |t| {
        temporary!(__tmp_1: [ i32 ; 1] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        {
            Constructor::constructor(
                (&raw mut (*t).v),
                (({
                    temporary!(
                        __tmp_0 = CxxInitializerList::new(
                            ({
                                temporary!(__tmp_1 = [1,]);
                                &mut __tmp_1
                            } as *const i32),
                            1
                        )
                    );
                    &mut __tmp_0
                })
                .bind_parameter_object(),),
            );
        }
    });
    object!(u, T, |u| <T as MoveConstructible>::move_constructor(
        u,
        RvalueRef::bind(&mut t)
    ));
    object!(w, T::constructor_1());
    assign!(w = RvalueRef(u));
    assert!(
        (((T::size(&raw const t,)) == (0)) && ((T::size(&raw const u,)) == (0)))
            && ((T::size(&raw const w,)) == (1))
    );
    return sum_0(&c);
}
pub unsafe fn __cpp2rust_init_globals() {}
