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
pub const Overload_kIntLvalueOverload: Overload = 3;
pub const Overload_kIntRvalueOverload: Overload = 4;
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
pub unsafe fn chosen_overload_2(_a0: *const i32) -> Overload {
    return Overload_kIntLvalueOverload;
}
pub unsafe fn chosen_overload_3(_a0: *mut i32) -> Overload {
    return Overload_kIntRvalueOverload;
}
pub unsafe fn copy_or_move_into_param_4(mut t: Tracked) -> Tracked {
    return {
        let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
        Tracked::move_from(&mut *__v.as_mut_ptr(), { &mut t });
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
    let mut a: Tracked = {
        let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
        Tracked::new(&mut *__v.as_mut_ptr(), { 5 });
        __v.assume_init()
    };
    assert!((((unsafe { chosen_overload_0(&a,) }) as i32) == (Overload_kLvalueOverload as i32)));
    assert!(((a.v) == (5)));
    assert!(
        (((unsafe { chosen_overload_1(&mut a,) }) as i32) == (Overload_kRvalueOverload as i32))
    );
    assert!(((a.v) == (5)));
    let mut b: Tracked = {
        let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
        Tracked::new(&mut *__v.as_mut_ptr(), { 6 });
        __v.assume_init()
    };
    let mut moved: Tracked = (unsafe {
        copy_or_move_into_param_4({
            let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
            Tracked::move_from(&mut *__v.as_mut_ptr(), { &mut b });
            __v.assume_init()
        })
    });
    assert!(((moved.v) == (6)));
    assert!(((moved.copies) == (0)));
    assert!(((moved.moves) == (2)));
    assert!(((b.v) == (0)));
    let mut c: Tracked = {
        let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
        Tracked::new(&mut *__v.as_mut_ptr(), { 7 });
        __v.assume_init()
    };
    let mut copied: Tracked = (unsafe {
        copy_or_move_into_param_4({
            let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
            Tracked::copy_from(&mut *__v.as_mut_ptr(), { &c });
            __v.assume_init()
        })
    });
    assert!(((copied.v) == (7)));
    assert!(((copied.copies) == (1)));
    assert!(((copied.moves) == (1)));
    assert!(((c.v) == (7)));
    let mut i: i32 = 8;
    assert!((((unsafe { chosen_overload_2(&i,) }) as i32) == (Overload_kIntLvalueOverload as i32)));
    assert!(
        (((unsafe { chosen_overload_3(&mut i,) }) as i32) == (Overload_kIntRvalueOverload as i32))
    );
    assert!(
        (((unsafe { chosen_overload_3(&mut i,) }) as i32) == (Overload_kIntRvalueOverload as i32))
    );
    assert!(((i) == (8)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
