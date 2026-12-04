extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, ConversionsUnsafe)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRefUnsafe<Owner >)]
pub struct Owner {
    pub p: *mut i32,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).p).write((Box::leak(Box::new(v)) as *mut i32));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRefUnsafe<Owner>) {
        let o = (o.as_ptr() as *mut Owner);
        (&raw mut (*this).p).write((*o).p);
        (*o).p = std::ptr::null_mut();
    }
    pub unsafe fn take(this: *mut Self) -> FnPtr<fn() -> i32> {
        return lambda_unsafe!(
            {
                let self_: Owner = {
                    let mut __v: Owner = ZeroInitializationUnsafe::zero_init();
                    Owner::constructor_3(&raw mut __v, RvalueRefUnsafe::bind(&mut (*this)));
                    __v
                };
            },
            || -> i32 {
                return (*self_.p);
            }
        );
    }
}
impl DestructibleUnsafe for Owner {
    unsafe fn destroy(this: *mut Self) {
        {
            let __p = (*this).p;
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
    object_unsafe!(o, Owner::constructor_1(5));
    let mut f: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let h: Owner = {
                let mut __v: Owner = ZeroInitializationUnsafe::zero_init();
                Owner::constructor_3(&raw mut __v, RvalueRefUnsafe::bind(&mut o));
                __v
            };
        },
        || -> i32 {
            return (*h.p);
        }
    );
    let _dtor_f = std::mem::DropGuard::new(&raw mut f, |__p| unsafe {
        DestructibleUnsafe::destroy(__p)
    });
    assert!((o.p).is_null());
    assert!(((unsafe { f.call() }) == (5)));
    let mut g: FnPtr<fn() -> i32> = f.move_from();
    let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
        DestructibleUnsafe::destroy(__p)
    });
    assert!(((unsafe { g.call() }) == (5)));
    let mut total: i32 = 0;
    let mut consume: FnPtr<fn()> = lambda_unsafe!(
        {
            let h: Owner = {
                let mut __v: Owner = ZeroInitializationUnsafe::zero_init();
                Owner::constructor_1(&raw mut __v, 7);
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
        DestructibleUnsafe::destroy(__p)
    });
    (unsafe { consume.call() });
    (unsafe { consume.call() });
    assert!(((total) == (7)));
    object_unsafe!(o2, Owner::constructor_1(9));
    let mut t: FnPtr<fn() -> i32> = (unsafe { Owner::take(&raw mut o2) });
    let _dtor_t = std::mem::DropGuard::new(&raw mut t, |__p| unsafe {
        DestructibleUnsafe::destroy(__p)
    });
    assert!((o2.p).is_null());
    assert!(((unsafe { t.call() }) == (9)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
