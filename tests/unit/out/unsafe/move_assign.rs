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
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    SwappableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRefUnsafe<MoveOnly >)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRefUnsafe<MoveOnly>) {
        let o = (o.as_ptr() as *mut MoveOnly);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignableUnsafe for MoveOnly {
    unsafe fn move_assign(this: *mut Self, o: RvalueRefUnsafe<MoveOnly>) -> *mut MoveOnly {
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
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, ConversionsUnsafe)]
#[constructor(constructor_1)]
pub struct ConstMoveAssign {
    pub mark: i32,
}
impl ConstMoveAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mark).write(0);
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
        unsafe {
            {
                let mut __v: ConstMoveAssign = ZeroInitializationUnsafe::zero_init();
                ConstMoveAssign::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn make_0(__return: *mut MoveOnly, mut v: i32) {
    object_unsafe!(m, MoveOnly::constructor_1(v));
    MoveOnly::constructor_3(__return, RvalueRefUnsafe::bind(&mut m));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, MoveOnly::constructor_1(1));
    object_unsafe!(b, MoveOnly::constructor_1(2));
    object_unsafe!(c, MoveOnly::constructor_1(3));
    assign_unsafe!(a = RvalueRefUnsafe(b));
    assert!(((a.v) == (2)));
    assert!(((b.v) == (0)));
    (unsafe {
        let mut _o: MoveOnly = ZeroInitializationUnsafe::zero_init();
        MoveOnly::constructor_1(&raw mut _o, 3);
        assign_unsafe!(b = RvalueRefUnsafe(_o))
    });
    assign_unsafe!(c = RvalueRefUnsafe((*assign_unsafe!(a = RvalueRefUnsafe(b)))));
    assert!((((b.v) == (0)) && ((a.v) == (0))) && ((c.v) == (3)));
    (unsafe {
        let mut _o: MoveOnly = ZeroInitializationUnsafe::zero_init();
        MoveOnly::constructor_1(&raw mut _o, 5);
        assign_unsafe!(a = RvalueRefUnsafe(_o))
    });
    assert!(((a.v) == (5)));
    (unsafe {
        let mut _o: MoveOnly = ZeroInitializationUnsafe::zero_init();
        (unsafe { make_0(&raw mut _o, 6) });
        assign_unsafe!(a = RvalueRefUnsafe(_o))
    });
    assert!(((a.v) == (6)));
    (unsafe {
        let _o: *mut MoveOnly = &mut a;
        assign_unsafe!(a = RvalueRefUnsafe(*_o))
    });
    assert!(((a.v) == (6)));
    let mut vec_: Vec<MoveOnly> = Vec::new();
    {
        let mut __tmp_1: MoveOnly = ZeroInitializationUnsafe::zero_init();
        match (({
            MoveOnly::constructor_1(&raw mut __tmp_1, 7);
            &mut __tmp_1
        } as *mut MoveOnly),)
        {
            (__tmp_0,) => vec_.push_moved(__tmp_0),
        }
    };
    object_unsafe!(d, MoveOnly::constructor_1(8));
    assign_unsafe!(vec_[(0_usize)] = RvalueRefUnsafe(d));
    assert!(((vec_[(0_usize)].v) == (8)));
    assert!(((d.v) == (0)));
    object_unsafe!(m, ConstMoveAssign::constructor_1());
    object_unsafe!(m1, ConstMoveAssign::constructor_1());
    object_unsafe!(m2, ConstMoveAssign::constructor_1());
    object_unsafe!(cm, ConstMoveAssign::constructor_1());
    (unsafe { ConstMoveAssign::operator_assign_2(&raw mut m1, &mut m) });
    (unsafe { ConstMoveAssign::operator_assign_3(&raw mut m2, &cm) });
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
