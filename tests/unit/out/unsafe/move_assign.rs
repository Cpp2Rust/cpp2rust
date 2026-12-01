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
    FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DestructibleUnsafe, SwappableUnsafe, Default,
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
    pub unsafe fn construct(&mut self) {
        (&raw mut self.mark).write(0);
    }
    pub unsafe fn operator_assign_2(&mut self, o: *mut ConstMoveAssign) -> *mut ConstMoveAssign {
        self.mark = (((*o).mark) + (1));
        return &mut (*(self as *mut ConstMoveAssign));
    }
    pub unsafe fn operator_assign_3(&mut self, o: *const ConstMoveAssign) -> *mut ConstMoveAssign {
        self.mark = (((*o).mark) + (10));
        return &mut (*(self as *mut ConstMoveAssign));
    }
}
impl Default for ConstMoveAssign {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ConstMoveAssign = <ConstMoveAssign>::zero_init();
                ConstMoveAssign::construct(&mut __v);
                __v
            }
        }
    }
}
pub unsafe fn make_0(mut v: i32) -> MoveOnly {
    let mut m: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut __v, { v });
        __v
    };
    return {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut m });
        __v
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut __v, { 1 });
        __v
    };
    let mut b: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut __v, { 2 });
        __v
    };
    let mut c: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut __v, { 3 });
        __v
    };
    (unsafe { MoveAssignableUnsafe::move_assign(&mut a, &mut b) });
    assert!(((a.v) == (2)));
    assert!(((b.v) == (0)));
    (unsafe {
        let mut _o: MoveOnly = {
            let mut __v: MoveOnly = <MoveOnly>::zero_init();
            MoveOnly::construct(&mut __v, { 3 });
            __v
        };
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
        let mut _o: MoveOnly = {
            let mut __v: MoveOnly = <MoveOnly>::zero_init();
            MoveOnly::construct(&mut __v, { 5 });
            __v
        };
        MoveAssignableUnsafe::move_assign(&mut a, &mut _o)
    });
    assert!(((a.v) == (5)));
    (unsafe {
        let mut _o: MoveOnly = (unsafe { make_0(6) });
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
        let __a1 = {
            let mut __v: MoveOnly = <MoveOnly>::zero_init();
            MoveOnly::construct(&mut __v, { 7 });
            __v
        };
        vec_.push(__a1)
    };
    let mut d: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut __v, { 8 });
        __v
    };
    (unsafe { MoveAssignableUnsafe::move_assign(&mut vec_[(0_usize)], &mut d) });
    assert!(((vec_[(0_usize)].v) == (8)));
    assert!(((d.v) == (0)));
    let mut m: ConstMoveAssign = {
        let mut __v: ConstMoveAssign = <ConstMoveAssign>::zero_init();
        ConstMoveAssign::construct(&mut __v);
        __v
    };
    let mut m1: ConstMoveAssign = {
        let mut __v: ConstMoveAssign = <ConstMoveAssign>::zero_init();
        ConstMoveAssign::construct(&mut __v);
        __v
    };
    let mut m2: ConstMoveAssign = {
        let mut __v: ConstMoveAssign = <ConstMoveAssign>::zero_init();
        ConstMoveAssign::construct(&mut __v);
        __v
    };
    let cm: ConstMoveAssign = {
        let mut __v: ConstMoveAssign = <ConstMoveAssign>::zero_init();
        ConstMoveAssign::construct(&mut __v);
        __v
    };
    (unsafe { ConstMoveAssign::operator_assign_2(&mut m1, &mut m) });
    (unsafe { ConstMoveAssign::operator_assign_3(&mut m2, &cm) });
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
