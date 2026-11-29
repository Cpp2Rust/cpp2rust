extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type Overload = u32;
pub const Overload_kLvalueOverload: Overload = 1;
pub const Overload_kRvalueOverload: Overload = 2;
#[repr(C)]
#[derive(VaArg, FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct Tracked {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl Tracked {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(Tracked {
            v: v,
            copies: 0,
            moves: 0,
        });
    }
    pub unsafe fn copy_from(&mut self, o: *const Tracked) {
        (self as *mut Self).write(Tracked {
            v: (*o).v,
            copies: (((*o).copies) + (1)),
            moves: (*o).moves,
        });
    }
    pub unsafe fn move_from(&mut self, o: *mut Tracked) {
        (self as *mut Self).write(Tracked {
            v: (*o).v,
            copies: (*o).copies,
            moves: (((*o).moves) + (1)),
        });
        (*o).v = 0;
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
            Tracked::copy_from(&mut *__v.as_mut_ptr(), self as *const Tracked);
            __v.assume_init()
        }
    }
}
pub unsafe fn chosen_overload_0(_a0: *const Tracked) -> Overload {
    return Overload_kLvalueOverload;
}
pub unsafe fn chosen_overload_1(_a0: *mut Tracked) -> Overload {
    return Overload_kRvalueOverload;
}
impl Holder {
    pub unsafe fn new_1(&mut self, x: *mut Tracked) {
        (self as *mut Self).write(Holder {
            t: {
                let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
                Tracked::copy_from(&mut *__v.as_mut_ptr(), { x });
                __v.assume_init()
            },
        });
    }
}
impl Holder {
    pub unsafe fn new_2(&mut self, x: *mut Tracked) {
        (self as *mut Self).write(Holder {
            t: {
                let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
                Tracked::move_from(&mut *__v.as_mut_ptr(), { x });
                __v.assume_init()
            },
        });
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(Tracked, new_1, mut_ptr)]
#[cpp_from_move(Tracked, new_2, ptr)]
pub struct Holder {
    pub t: Tracked,
}
impl Holder {
    pub unsafe fn move_from(&mut self, _a0: *mut Holder) {
        (self as *mut Self).write(Holder {
            t: {
                let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
                Tracked::move_from(&mut *__v.as_mut_ptr(), { &mut (*_a0).t });
                __v.assume_init()
            },
        });
    }
}
pub unsafe fn forward_once_2(x: *mut Tracked) -> Overload {
    return (unsafe { chosen_overload_0(x) });
}
pub unsafe fn forward_once_3(x: *mut Tracked) -> Overload {
    return (unsafe { chosen_overload_1(x) });
}
pub unsafe fn forward_twice_4(x: *mut Tracked) -> Overload {
    return (unsafe { forward_once_2(x) });
}
pub unsafe fn forward_twice_5(x: *mut Tracked) -> Overload {
    return (unsafe { forward_once_3(x) });
}
pub unsafe fn forward_into_ctor_6(x: *mut Tracked) -> Holder {
    return {
        let mut __v = ::std::mem::MaybeUninit::<Holder>::uninit();
        Holder::new_1(&mut *__v.as_mut_ptr(), { x });
        __v.assume_init()
    };
}
pub unsafe fn forward_into_ctor_7(x: *mut Tracked) -> Holder {
    return {
        let mut __v = ::std::mem::MaybeUninit::<Holder>::uninit();
        Holder::new_2(&mut *__v.as_mut_ptr(), { x });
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
    let mut lvalue: Tracked = {
        let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
        Tracked::new(&mut *__v.as_mut_ptr(), { 7 });
        __v.assume_init()
    };
    assert!(
        (((unsafe { forward_once_2(&mut lvalue,) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(((lvalue.v) == (7)));
    assert!(
        (((unsafe {
            let mut _x: Tracked = {
                let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
                Tracked::new(&mut *__v.as_mut_ptr(), { 8 });
                __v.assume_init()
            };
            forward_once_3(&mut _x)
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    let mut relayed: Tracked = {
        let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
        Tracked::new(&mut *__v.as_mut_ptr(), { 9 });
        __v.assume_init()
    };
    assert!(
        (((unsafe { forward_twice_4(&mut relayed,) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(((relayed.v) == (9)));
    assert!(
        (((unsafe {
            let mut _x: Tracked = {
                let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
                Tracked::new(&mut *__v.as_mut_ptr(), { 10 });
                __v.assume_init()
            };
            forward_twice_5(&mut _x)
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    let mut kept: Tracked = {
        let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
        Tracked::new(&mut *__v.as_mut_ptr(), { 11 });
        __v.assume_init()
    };
    let mut from_lvalue: Holder = (unsafe { forward_into_ctor_6(&mut kept) });
    assert!(((from_lvalue.t.v) == (11)));
    assert!(((from_lvalue.t.copies) == (1)));
    assert!(((from_lvalue.t.moves) == (0)));
    assert!(((kept.v) == (11)));
    let mut from_rvalue: Holder = (unsafe {
        let mut _x: Tracked = {
            let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
            Tracked::new(&mut *__v.as_mut_ptr(), { 12 });
            __v.assume_init()
        };
        forward_into_ctor_7(&mut _x)
    });
    assert!(((from_rvalue.t.v) == (12)));
    assert!(((from_rvalue.t.copies) == (0)));
    assert!(((from_rvalue.t.moves) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
