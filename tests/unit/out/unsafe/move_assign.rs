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
#[derive(CppRecord, DefaultInitializable, Swappable, Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRef<MoveOnly >)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<MoveOnly>) {
        let o = (o.as_ptr() as *mut MoveOnly);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignable for MoveOnly {
    unsafe fn move_assign(this: *mut Self, o: RvalueRef<MoveOnly>) -> *mut MoveOnly {
        let o = (o.as_ptr() as *mut MoveOnly);
        if ((this) == (o)) {
            return &mut (*this);
        }
        (*this).v = (*o).v;
        (*o).v = 0;
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Conversions)]
#[constructor(constructor_1)]
pub struct ConstMoveAssign {
    pub mark: i32,
}
impl ConstMoveAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_assign_2(
        this: *mut Self,
        o: *mut ConstMoveAssign,
    ) -> *mut ConstMoveAssign {
        (*this).mark = (((*o).mark) + (1));
        return &mut (*this);
    }
    pub unsafe fn operator_assign_3(
        this: *mut Self,
        o: *const ConstMoveAssign,
    ) -> *mut ConstMoveAssign {
        (*this).mark = (((*o).mark) + (10));
        return &mut (*this);
    }
}
impl Default for ConstMoveAssign {
    fn default() -> Self {
        unsafe { ConstMoveAssign { mark: 0 } }
    }
}
pub unsafe fn make_0(__return: *mut MoveOnly, mut v: i32) {
    object!(m, MoveOnly::constructor_1(v));
    MoveOnly::constructor_3(__return, RvalueRef::bind(&mut m));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, MoveOnly::constructor_1(1));
    object!(b, MoveOnly::constructor_1(2));
    object!(c, MoveOnly::constructor_1(3));
    assign!(a = RvalueRef(b));
    assert!(((a.v) == (2)));
    assert!(((b.v) == (0)));
    ({
        let mut _o: MoveOnly = ZeroInitialization::zero_init();
        MoveOnly::constructor_1(&raw mut _o, 3);
        assign!(b = RvalueRef(_o))
    });
    assign!(c = RvalueRef((*assign!(a = RvalueRef(b)))));
    assert!((((b.v) == (0)) && ((a.v) == (0))) && ((c.v) == (3)));
    ({
        let mut _o: MoveOnly = ZeroInitialization::zero_init();
        MoveOnly::constructor_1(&raw mut _o, 5);
        assign!(a = RvalueRef(_o))
    });
    assert!(((a.v) == (5)));
    ({
        let mut _o: MoveOnly = ZeroInitialization::zero_init();
        make_0(&raw mut _o, 6);
        assign!(a = RvalueRef(_o))
    });
    assert!(((a.v) == (6)));
    ({
        let _o: *mut MoveOnly = &mut a;
        assign!(a = RvalueRef(*_o))
    });
    assert!(((a.v) == (6)));
    let mut vec_: UnsafeCxxVector<MoveOnly, UnsafeCxxStdAllocator<MoveOnly>> = {
        let mut __v: UnsafeCxxVector<MoveOnly, UnsafeCxxStdAllocator<MoveOnly>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue(
        (&mut vec_).bind::<LvalueRef<UnsafeCxxVector<MoveOnly, UnsafeCxxStdAllocator<MoveOnly>>>>(),
        (temporary!(MoveOnly::constructor_1(7))).bind::<RvalueRef<MoveOnly>>(),
    );
    object!(d, MoveOnly::constructor_1(8));
    assign!(
        (*UnsafeCxxVector::element(
            (&mut vec_)
                .bind::<LvalueRef<UnsafeCxxVector<MoveOnly, UnsafeCxxStdAllocator<MoveOnly>>>>(),
            0_usize
        )) = RvalueRef(d)
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut vec_)
                .bind::<LvalueRef<UnsafeCxxVector<MoveOnly, UnsafeCxxStdAllocator<MoveOnly>>>>(),
            0_usize
        ))
        .v) == (8))
    );
    assert!(((d.v) == (0)));
    let mut m: ConstMoveAssign = <ConstMoveAssign>::default();
    let mut m1: ConstMoveAssign = <ConstMoveAssign>::default();
    let mut m2: ConstMoveAssign = <ConstMoveAssign>::default();
    let cm: ConstMoveAssign = <ConstMoveAssign>::default();
    ConstMoveAssign::operator_assign_2(&raw mut m1, &mut m);
    ConstMoveAssign::operator_assign_3(&raw mut m2, &cm);
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
