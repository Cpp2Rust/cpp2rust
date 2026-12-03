extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe)]
pub struct Owner {
    pub p: *mut i32,
}
impl Owner {
    pub unsafe fn take(this: *mut Self) -> FnPtr<fn() -> i32> {
        return lambda_unsafe!(
            {
                let self_: Owner = {
                    let mut __v: Owner = <Owner>::zero_init();
                    ConvertibleToUnsafe::convert(
                        <RvalueRefUnsafe<Owner>>::bind(&mut (*this)),
                        &raw mut __v,
                    );
                    __v
                };
            },
            || -> i32 {
                return (*self_.p);
            }
        );
    }
}
impl ConstructibleFromUnsafe<(i32,)> for Owner {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).p).write((Box::leak(Box::new(v)) as *mut i32));
    }
}
impl ConvertibleToUnsafe<Owner> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Owner {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Owner as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Owner> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Owner {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Owner as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Owner> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Owner {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<Owner>,)) {
        let o = (o.as_ptr() as *mut Owner);
        (&raw mut (*this).p).write((*o).p);
        (*o).p = std::ptr::null_mut();
    }
}
impl MoveConstructibleUnsafe for Owner {}
impl ConvertibleToUnsafe<Owner> for RvalueRefUnsafe<Owner> {}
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
    object_unsafe!(o, Owner, (i32,), (5,));
    let mut f: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let h: Owner = {
                let mut __v: Owner = <Owner>::zero_init();
                ConvertibleToUnsafe::convert(<RvalueRefUnsafe<Owner>>::bind(&mut o), &raw mut __v);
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
                let mut __v: Owner = <Owner>::zero_init();
                <Owner as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (7,));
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
    object_unsafe!(o2, Owner, (i32,), (9,));
    let mut t: FnPtr<fn() -> i32> = (unsafe { Owner::take(&raw mut o2) });
    let _dtor_t = std::mem::DropGuard::new(&raw mut t, |__p| unsafe {
        DestructibleUnsafe::destroy(__p)
    });
    assert!((o2.p).is_null());
    assert!(((unsafe { t.call() }) == (9)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
