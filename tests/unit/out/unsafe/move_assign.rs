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
    DestructibleUnsafe,
    DefaultConstructibleUnsafe,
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
impl MoveConstructibleUnsafe for MoveOnly {
    unsafe fn move_constructor(&mut self, o: *mut MoveOnly) {
        (&raw mut self.v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignableUnsafe for MoveOnly {
    unsafe fn move_assign(&mut self, o: *mut MoveOnly) -> *mut MoveOnly {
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
impl DefaultConstructibleUnsafe for ConstMoveAssign {
    unsafe fn default_constructor(&mut self) {
        (&raw mut self.mark).write(0);
    }
}
impl Default for ConstMoveAssign {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ConstMoveAssign = <ConstMoveAssign>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&mut __v);
                __v
            }
        }
    }
}
pub unsafe fn make_0(this: *mut MoveOnly, mut v: i32) {
    let mut m: MoveOnly = <MoveOnly>::zero_init();
    MoveOnly::construct(&mut m, { v });
    MoveConstructibleUnsafe::move_constructor(&mut *this, { &mut m });
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: MoveOnly = <MoveOnly>::zero_init();
    MoveOnly::construct(&mut a, { 1 });
    let mut b: MoveOnly = <MoveOnly>::zero_init();
    MoveOnly::construct(&mut b, { 2 });
    let mut c: MoveOnly = <MoveOnly>::zero_init();
    MoveOnly::construct(&mut c, { 3 });
    (unsafe { MoveAssignableUnsafe::move_assign(&mut a, &mut b) });
    assert!(((a.v) == (2)));
    assert!(((b.v) == (0)));
    (unsafe {
        let mut _o: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut _o, { 3 });
        MoveAssignableUnsafe::move_assign(&mut b, &mut _o)
    });
    (unsafe {
        MoveAssignableUnsafe::move_assign(
            &mut c,
            &mut (*(unsafe { MoveAssignableUnsafe::move_assign(&mut a, &mut b) })),
        )
    });
    assert!((((b.v) == (0)) && ((a.v) == (0))) && ((c.v) == (3)));
    (unsafe {
        let mut _o: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut _o, { 5 });
        MoveAssignableUnsafe::move_assign(&mut a, &mut _o)
    });
    assert!(((a.v) == (5)));
    (unsafe {
        let mut _o: MoveOnly = <MoveOnly>::zero_init();
        (unsafe { make_0(&mut _o, 6) });
        MoveAssignableUnsafe::move_assign(&mut a, &mut _o)
    });
    assert!(((a.v) == (6)));
    (unsafe {
        let _o: *mut MoveOnly = &mut a;
        MoveAssignableUnsafe::move_assign(&mut a, _o)
    });
    assert!(((a.v) == (6)));
    let mut vec_: Vec<MoveOnly> = Vec::new();
    {
        let mut __tmp_0: MoveOnly = <MoveOnly>::zero_init();
        {
            let __a1 = move_constructed_unsafe(
                &raw mut (*{
                    MoveOnly::construct(&mut __tmp_0, { 7 });
                    &mut __tmp_0
                }),
            );
            vec_.push(__a1)
        }
    };
    let mut d: MoveOnly = <MoveOnly>::zero_init();
    MoveOnly::construct(&mut d, { 8 });
    (unsafe { MoveAssignableUnsafe::move_assign(&mut vec_[(0_usize)], &mut d) });
    assert!(((vec_[(0_usize)].v) == (8)));
    assert!(((d.v) == (0)));
    let mut m: ConstMoveAssign = <ConstMoveAssign>::zero_init();
    DefaultConstructibleUnsafe::default_constructor(&mut m);
    let mut m1: ConstMoveAssign = <ConstMoveAssign>::zero_init();
    DefaultConstructibleUnsafe::default_constructor(&mut m1);
    let mut m2: ConstMoveAssign = <ConstMoveAssign>::zero_init();
    DefaultConstructibleUnsafe::default_constructor(&mut m2);
    let mut cm: ConstMoveAssign = <ConstMoveAssign>::zero_init();
    DefaultConstructibleUnsafe::default_constructor(&mut cm);
    (unsafe { ConstMoveAssign::operator_assign_2(&mut m1, &mut m) });
    (unsafe { ConstMoveAssign::operator_assign_3(&mut m2, &cm) });
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
