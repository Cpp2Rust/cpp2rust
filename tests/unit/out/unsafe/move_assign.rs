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
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, SwappableUnsafe, Default,
)]
pub struct MoveOnly {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for MoveOnly {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<MoveOnly> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for MoveOnly {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <MoveOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<MoveOnly> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for MoveOnly {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <MoveOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<MoveOnly> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for MoveOnly {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<MoveOnly>,)) {
        let o = (o.as_ptr() as *mut MoveOnly);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for MoveOnly {}
impl ConvertibleToUnsafe<MoveOnly> for RvalueRefUnsafe<MoveOnly> {}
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
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct ConstMoveAssign {
    pub mark: i32,
}
impl ConstMoveAssign {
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
impl ConstructibleFromUnsafe<()> for ConstMoveAssign {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).mark).write(0);
    }
}
impl Default for ConstMoveAssign {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ConstMoveAssign = <ConstMoveAssign>::zero_init();
                <ConstMoveAssign as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            }
        }
    }
}
pub unsafe fn make_0(__return: *mut MoveOnly, mut v: i32) {
    object_unsafe!(m, MoveOnly, (i32,), (v,));
    ConvertibleToUnsafe::convert(<RvalueRefUnsafe<MoveOnly>>::bind(&mut m), __return);
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, MoveOnly, (i32,), (1,));
    object_unsafe!(b, MoveOnly, (i32,), (2,));
    object_unsafe!(c, MoveOnly, (i32,), (3,));
    assign_unsafe!(a = RvalueRefUnsafe(b));
    assert!(((a.v) == (2)));
    assert!(((b.v) == (0)));
    (unsafe {
        let mut _o: MoveOnly = <MoveOnly>::zero_init();
        <MoveOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _o, (3,));
        assign_unsafe!(b = RvalueRefUnsafe(_o))
    });
    assign_unsafe!(c = RvalueRefUnsafe((*assign_unsafe!(a = RvalueRefUnsafe(b)))));
    assert!((((b.v) == (0)) && ((a.v) == (0))) && ((c.v) == (3)));
    (unsafe {
        let mut _o: MoveOnly = <MoveOnly>::zero_init();
        <MoveOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _o, (5,));
        assign_unsafe!(a = RvalueRefUnsafe(_o))
    });
    assert!(((a.v) == (5)));
    (unsafe {
        let mut _o: MoveOnly = <MoveOnly>::zero_init();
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
        let mut __tmp_1: MoveOnly = <MoveOnly>::zero_init();
        match (({
            <MoveOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __tmp_1, (7,));
            &mut __tmp_1
        } as *mut MoveOnly),)
        {
            (__tmp_0,) => vec_.push_moved(__tmp_0),
        }
    };
    object_unsafe!(d, MoveOnly, (i32,), (8,));
    assign_unsafe!(vec_[(0_usize)] = RvalueRefUnsafe(d));
    assert!(((vec_[(0_usize)].v) == (8)));
    assert!(((d.v) == (0)));
    object_unsafe!(m, ConstMoveAssign);
    object_unsafe!(m1, ConstMoveAssign);
    object_unsafe!(m2, ConstMoveAssign);
    object_unsafe!(cm, ConstMoveAssign);
    (unsafe { ConstMoveAssign::operator_assign_2(&raw mut m1, &mut m) });
    (unsafe { ConstMoveAssign::operator_assign_3(&raw mut m2, &cm) });
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
