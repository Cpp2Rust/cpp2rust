extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, construct, value)]
pub struct Owner {
    pub p: *mut i32,
}
impl Owner {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.p).write((Box::leak(Box::new(v)) as *mut i32));
    }
    pub unsafe fn take(&mut self) -> FnPtr<fn() -> i32> {
        return lambda_unsafe!(
            {
                let self_: Owner = {
                    let mut __v: Owner = <Owner>::zero_init();
                    MoveConstructibleUnsafe::move_constructor(&mut __v, {
                        &mut (*(self as *mut Owner))
                    });
                    __v
                };
            },
            || -> i32 {
                return (*self_.p);
            }
        );
    }
}
impl MoveConstructibleUnsafe for Owner {
    unsafe fn move_constructor(&mut self, o: *mut Owner) {
        (&raw mut self.p).write((*o).p);
        (*o).p = std::ptr::null_mut();
    }
}
impl DestructibleUnsafe for Owner {
    unsafe fn destroy(&mut self) {
        {
            let __p = self.p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut o: Owner = {
        let mut __v: Owner = <Owner>::zero_init();
        Owner::construct(&mut __v, { 5 });
        __v
    };
    let _dtor_o = std::mem::DropGuard::new(&raw mut o, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let mut f: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let h: Owner = {
                let mut __v: Owner = <Owner>::zero_init();
                MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut o });
                __v
            };
        },
        || -> i32 {
            return (*h.p);
        }
    );
    let _dtor_f = std::mem::DropGuard::new(&raw mut f, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    assert!((o.p).is_null());
    assert!(((unsafe { f.call() }) == (5)));
    let mut g: FnPtr<fn() -> i32> = f.move_from();
    let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    assert!(((unsafe { g.call() }) == (5)));
    let mut total: i32 = 0;
    let mut consume: FnPtr<fn()> = lambda_unsafe!(
        {
            let h: Owner = {
                let mut __v: Owner = <Owner>::zero_init();
                Owner::construct(&mut __v, { 7 });
                __v
            };
            let total: *mut i32 = &mut total;
        },
        || {
            (*total) += (*h.p);
            (*h.p) = 0;
        }
    );
    let _dtor_consume = std::mem::DropGuard::new(&raw mut consume, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    (unsafe { consume.call() });
    (unsafe { consume.call() });
    assert!(((total) == (7)));
    let mut o2: Owner = {
        let mut __v: Owner = <Owner>::zero_init();
        Owner::construct(&mut __v, { 9 });
        __v
    };
    let _dtor_o2 = std::mem::DropGuard::new(&raw mut o2, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let mut t: FnPtr<fn() -> i32> = (unsafe { Owner::take(&mut o2) });
    let _dtor_t = std::mem::DropGuard::new(&raw mut t, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    assert!((o2.p).is_null());
    assert!(((unsafe { t.call() }) == (9)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
