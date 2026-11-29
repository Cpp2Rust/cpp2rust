extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, MoveAssignUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(MoveOnly { v: v });
    }
    pub unsafe fn move_from(&mut self, o: *mut MoveOnly) {
        (self as *mut Self).write(MoveOnly { v: (*o).v });
        (*o).v = 0;
    }
    pub unsafe fn move_assign(&mut self, o: *mut MoveOnly) -> *mut MoveOnly {
        if ((self as *mut MoveOnly) == (o)) {
            return &mut (*(self as *mut MoveOnly));
        }
        self.v = (*o).v;
        (*o).v = 0;
        return &mut (*(self as *mut MoveOnly));
    }
}
#[repr(C)]
#[derive(FnPtrArg)]
pub struct ConstMoveAssign {
    pub mark: i32,
}
impl ConstMoveAssign {
    pub unsafe fn new(&mut self) {
        (self as *mut Self).write(ConstMoveAssign { mark: 0 });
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
                let mut __v = ::std::mem::MaybeUninit::<ConstMoveAssign>::uninit();
                ConstMoveAssign::new(&mut *__v.as_mut_ptr());
                __v.assume_init()
            }
        }
    }
}
pub unsafe fn make_0(mut v: i32) -> MoveOnly {
    let mut m: MoveOnly = {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::new(&mut *__v.as_mut_ptr(), { v });
        __v.assume_init()
    };
    return {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::move_from(&mut *__v.as_mut_ptr(), { &mut m });
        __v.assume_init()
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
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::new(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    };
    let mut b: MoveOnly = {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::new(&mut *__v.as_mut_ptr(), { 2 });
        __v.assume_init()
    };
    let mut c: MoveOnly = {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::new(&mut *__v.as_mut_ptr(), { 3 });
        __v.assume_init()
    };
    (unsafe { MoveOnly::move_assign(&mut a, &mut b) });
    assert!(((a.v) == (2)));
    assert!(((b.v) == (0)));
    (unsafe {
        let mut _o: MoveOnly = {
            let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
            MoveOnly::new(&mut *__v.as_mut_ptr(), { 3 });
            __v.assume_init()
        };
        MoveOnly::move_assign(&mut b, &mut _o)
    });
    (unsafe {
        MoveOnly::move_assign(
            &mut c,
            &mut (*(unsafe { MoveOnly::move_assign(&mut a, &mut b) })),
        )
    });
    assert!((((b.v) == (0)) && ((a.v) == (0))) && ((c.v) == (3)));
    (unsafe {
        let mut _o: MoveOnly = {
            let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
            MoveOnly::new(&mut *__v.as_mut_ptr(), { 5 });
            __v.assume_init()
        };
        MoveOnly::move_assign(&mut a, &mut _o)
    });
    assert!(((a.v) == (5)));
    (unsafe {
        let mut _o: MoveOnly = (unsafe { make_0(6) });
        MoveOnly::move_assign(&mut a, &mut _o)
    });
    assert!(((a.v) == (6)));
    (unsafe {
        let _o: *mut MoveOnly = &mut a;
        MoveOnly::move_assign(&mut a, _o)
    });
    assert!(((a.v) == (6)));
    let mut vec_: Vec<MoveOnly> = Vec::new();
    {
        let __a1 = {
            let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
            MoveOnly::new(&mut *__v.as_mut_ptr(), { 7 });
            __v.assume_init()
        };
        vec_.push(__a1)
    };
    let mut d: MoveOnly = {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::new(&mut *__v.as_mut_ptr(), { 8 });
        __v.assume_init()
    };
    (unsafe { MoveOnly::move_assign(&mut vec_[(0_usize)], &mut d) });
    assert!(((vec_[(0_usize)].v) == (8)));
    assert!(((d.v) == (0)));
    let mut m: ConstMoveAssign = {
        let mut __v = ::std::mem::MaybeUninit::<ConstMoveAssign>::uninit();
        ConstMoveAssign::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    let mut m1: ConstMoveAssign = {
        let mut __v = ::std::mem::MaybeUninit::<ConstMoveAssign>::uninit();
        ConstMoveAssign::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    let mut m2: ConstMoveAssign = {
        let mut __v = ::std::mem::MaybeUninit::<ConstMoveAssign>::uninit();
        ConstMoveAssign::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    let cm: ConstMoveAssign = {
        let mut __v = ::std::mem::MaybeUninit::<ConstMoveAssign>::uninit();
        ConstMoveAssign::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    (unsafe { ConstMoveAssign::operator_assign_2(&mut m1, &mut m) });
    (unsafe { ConstMoveAssign::operator_assign_3(&mut m2, &cm) });
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
