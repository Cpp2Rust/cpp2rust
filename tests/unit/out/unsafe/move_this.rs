extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(VaArg, FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct Chain {
    pub v: i32,
}
impl Chain {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(Chain { v: v });
    }
    pub unsafe fn copy_from(&mut self, o: *const Chain) {
        (self as *mut Self).write(Chain {
            v: (((*o).v) + (100)),
        });
    }
    pub unsafe fn move_from(&mut self, o: *mut Chain) {
        (self as *mut Self).write(Chain {
            v: (((*o).v) + (1)),
        });
        (*o).v = 0;
    }
    pub unsafe fn add_4(&mut self, mut n: i32) -> *mut Chain {
        self.v += n;
        return &mut (*(self as *mut Chain));
    }
    pub unsafe fn add_5(&mut self, mut n: i32) -> *mut Chain {
        self.v += n;
        return &mut (*(self as *mut Chain));
    }
    pub unsafe fn take(&mut self) -> Chain {
        return {
            let mut __v = ::std::mem::MaybeUninit::<Chain>::uninit();
            Chain::move_from(&mut *__v.as_mut_ptr(), { &mut (*(self as *mut Chain)) });
            __v.assume_init()
        };
    }
    pub unsafe fn copy(&self) -> Chain {
        return {
            let mut __v = ::std::mem::MaybeUninit::<Chain>::uninit();
            Chain::copy_from(&mut *__v.as_mut_ptr(), { &(*(self as *const Chain)) });
            __v.assume_init()
        };
    }
    pub unsafe fn self_(&mut self) -> *mut Chain {
        return &mut (*(self as *mut Chain));
    }
}
impl Clone for Chain {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<Chain>::uninit();
            Chain::copy_from(&mut *__v.as_mut_ptr(), self as *const Chain);
            __v.assume_init()
        }
    }
}
pub unsafe fn consume_0(mut c: Chain) -> i32 {
    return c.v;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Chain = {
        let mut __v = ::std::mem::MaybeUninit::<Chain>::uninit();
        Chain::new(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    };
    (unsafe { Chain::add_4(&mut (*(unsafe { Chain::add_4(&mut a, 1) })), 1) });
    assert!(((a.v) == (3)));
    let mut b0: Chain = {
        let mut __v = ::std::mem::MaybeUninit::<Chain>::uninit();
        Chain::new(&mut *__v.as_mut_ptr(), { 5 });
        __v.assume_init()
    };
    let mut b: Chain = {
        let mut __v = ::std::mem::MaybeUninit::<Chain>::uninit();
        Chain::move_from(&mut *__v.as_mut_ptr(), {
            (unsafe { Chain::add_5(&mut (*(unsafe { Chain::add_5(&mut b0, 1) })), 1) })
        });
        __v.assume_init()
    };
    assert!(((b.v) == (8)) && ((b0.v) == (0)));
    let mut c: Chain = (unsafe {
        Chain::take(&mut {
            let mut __v = ::std::mem::MaybeUninit::<Chain>::uninit();
            Chain::new(&mut *__v.as_mut_ptr(), { 10 });
            __v.assume_init()
        })
    });
    assert!(((c.v) == (11)));
    let mut d: Chain = (unsafe { Chain::copy(&c) });
    assert!(((d.v) == (111)) && ((c.v) == (11)));
    let mut g: Chain = {
        let mut __v = ::std::mem::MaybeUninit::<Chain>::uninit();
        Chain::new(&mut *__v.as_mut_ptr(), { 20 });
        __v.assume_init()
    };
    assert!(
        ((unsafe {
            consume_0({
                let mut __v = ::std::mem::MaybeUninit::<Chain>::uninit();
                Chain::move_from(&mut *__v.as_mut_ptr(), {
                    (unsafe { Chain::self_(&mut g) })
                });
                __v.assume_init()
            })
        }) == (21))
    );
    let mut e: Chain = {
        let mut __v = ::std::mem::MaybeUninit::<Chain>::uninit();
        Chain::new(&mut *__v.as_mut_ptr(), { 30 });
        __v.assume_init()
    };
    let mut f: Chain = (unsafe { Chain::take(&mut e) });
    assert!(((f.v) == (31)) && ((e.v) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
