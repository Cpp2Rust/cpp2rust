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
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for MoveOnly {
    unsafe fn constructor(&mut self, (o,): (RvalueRefUnsafe<MoveOnly>,)) {
        let o = (o.as_ptr() as *mut MoveOnly);
        (&raw mut self.v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for MoveOnly {}
impl MoveAssignableUnsafe for MoveOnly {
    unsafe fn move_assign(&mut self, o: RvalueRefUnsafe<MoveOnly>) -> *mut MoveOnly {
        let o = (o.as_ptr() as *mut MoveOnly);
        if ((self as *mut MoveOnly) == (o)) {
            return &mut (*(self as *mut MoveOnly));
        }
        self.v = (*o).v;
        (*o).v = 0;
        return &mut (*(self as *mut MoveOnly));
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct ConstMoveAssign {
    pub mark: i32,
}
impl ConstMoveAssign {
    pub unsafe fn operator_assign_2(&mut self, o: *mut ConstMoveAssign) -> *mut ConstMoveAssign {
        self.mark = (((*o).mark) + (1));
        return &mut (*(self as *mut ConstMoveAssign));
    }
    pub unsafe fn operator_assign_3(&mut self, o: *const ConstMoveAssign) -> *mut ConstMoveAssign {
        self.mark = (((*o).mark) + (10));
        return &mut (*(self as *mut ConstMoveAssign));
    }
}
impl ConstructibleFromUnsafe<()> for ConstMoveAssign {
    unsafe fn constructor(&mut self, (): ()) {
        (&raw mut self.mark).write(0);
    }
}
impl DefaultConstructibleUnsafe for ConstMoveAssign {}
impl Default for ConstMoveAssign {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ConstMoveAssign = <ConstMoveAssign>::zero_init();
                <ConstMoveAssign as ConstructibleFromUnsafe<()>>::constructor(&mut __v, ());
                __v
            }
        }
    }
}
pub unsafe fn make_0(this: *mut MoveOnly, mut v: i32) {
    object_unsafe!(m, MoveOnly(v));
    <MoveOnly as ConstructibleFromUnsafe<(RvalueRefUnsafe<MoveOnly>,)>>::constructor(
        &mut *this,
        (RvalueRefUnsafe::bind(&mut m),),
    );
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, MoveOnly(1));
    object_unsafe!(b, MoveOnly(2));
    object_unsafe!(c, MoveOnly(3));
    assign_unsafe!(a = RvalueRefUnsafe(b));
    assert!(((a.v) == (2)));
    assert!(((b.v) == (0)));
    (unsafe {
        let mut _o: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut _o, 3);
        assign_unsafe!(b = RvalueRefUnsafe(_o))
    });
    assign_unsafe!(c = RvalueRefUnsafe((*assign_unsafe!(a = RvalueRefUnsafe(b)))));
    assert!((((b.v) == (0)) && ((a.v) == (0))) && ((c.v) == (3)));
    (unsafe {
        let mut _o: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut _o, 5);
        assign_unsafe!(a = RvalueRefUnsafe(_o))
    });
    assert!(((a.v) == (5)));
    (unsafe {
        let mut _o: MoveOnly = <MoveOnly>::zero_init();
        (unsafe { make_0(&mut _o, 6) });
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
            MoveOnly::construct(&mut __tmp_1, 7);
            &mut __tmp_1
        } as *mut MoveOnly),)
        {
            (__tmp_0,) => vec_.push_moved(__tmp_0),
        }
    };
    object_unsafe!(d, MoveOnly(8));
    assign_unsafe!(vec_[(0_usize)] = RvalueRefUnsafe(d));
    assert!(((vec_[(0_usize)].v) == (8)));
    assert!(((d.v) == (0)));
    object_unsafe!(m, ConstMoveAssign);
    object_unsafe!(m1, ConstMoveAssign);
    object_unsafe!(m2, ConstMoveAssign);
    object_unsafe!(cm, ConstMoveAssign);
    (unsafe { ConstMoveAssign::operator_assign_2(&mut m1, &mut m) });
    (unsafe { ConstMoveAssign::operator_assign_3(&mut m2, &cm) });
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
