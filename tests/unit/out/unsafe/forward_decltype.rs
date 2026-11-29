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
pub unsafe fn forward_by_decltype_2(x: *mut Tracked) -> Overload {
    return (unsafe { chosen_overload_0(x) });
}
pub unsafe fn forward_by_decltype_3(x: *mut Tracked) -> Overload {
    return (unsafe { chosen_overload_1(x) });
}
pub unsafe fn forward_abbreviated_4(x: *mut Tracked) -> Overload {
    return (unsafe { chosen_overload_0(x) });
}
pub unsafe fn forward_abbreviated_5(x: *mut Tracked) -> Overload {
    return (unsafe { chosen_overload_1(x) });
}
pub unsafe fn forward_abbreviated_pack_6(args_0: *mut Tracked, args_1: *mut Tracked) -> i32 {
    return (((unsafe { chosen_overload_0(args_0) }) as i32)
        + ((unsafe { chosen_overload_1(args_1) }) as i32));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Tracked = {
        let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
        Tracked::new(&mut *__v.as_mut_ptr(), { 3 });
        __v.assume_init()
    };
    assert!(
        (((unsafe { forward_by_decltype_2(&mut a,) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(((a.v) == (3)));
    assert!(
        (((unsafe {
            let mut _x: Tracked = {
                let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
                Tracked::new(&mut *__v.as_mut_ptr(), { 4 });
                __v.assume_init()
            };
            forward_by_decltype_3(&mut _x)
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    let mut b: Tracked = {
        let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
        Tracked::new(&mut *__v.as_mut_ptr(), { 5 });
        __v.assume_init()
    };
    assert!(
        (((unsafe { forward_abbreviated_4(&mut b,) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(((b.v) == (5)));
    assert!(
        (((unsafe {
            let mut _x: Tracked = {
                let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
                Tracked::new(&mut *__v.as_mut_ptr(), { 6 });
                __v.assume_init()
            };
            forward_abbreviated_5(&mut _x)
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    let mut c: Tracked = {
        let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
        Tracked::new(&mut *__v.as_mut_ptr(), { 7 });
        __v.assume_init()
    };
    assert!(
        ((unsafe {
            let mut _args_1: Tracked = {
                let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
                Tracked::new(&mut *__v.as_mut_ptr(), { 8 });
                __v.assume_init()
            };
            forward_abbreviated_pack_6(&mut c, &mut _args_1)
        }) == ((Overload_kLvalueOverload as i32) + (Overload_kRvalueOverload as i32)))
    );
    assert!(((c.v) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
