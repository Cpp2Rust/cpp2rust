extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(VaArg, FnPtrArg, MoveCtorUnsafe)]
pub struct Counted {
    pub copies: i32,
    pub moves: i32,
}
impl Counted {
    pub unsafe fn new(this: *mut Self) {
        this.write(Self {
            copies: 0,
            moves: 0,
        });
    }
    pub unsafe fn copy_from(this: *mut Self, o: *const Counted) {
        this.write(Self {
            copies: (((*o).copies) + (1)),
            moves: (*o).moves,
        });
    }
    pub unsafe fn move_from(this: *mut Self, o: *mut Counted) {
        this.write(Self {
            copies: (*o).copies,
            moves: (((*o).moves) + (1)),
        });
    }
}
impl Clone for Counted {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
            Counted::copy_from(__v.as_mut_ptr(), self as *const Counted);
            __v.assume_init()
        }
    }
}
impl Default for Counted {
    fn default() -> Self {
        unsafe {
            {
                let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
                Counted::new(__v.as_mut_ptr());
                __v.assume_init()
            }
        }
    }
}
pub static mut drops_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(VaArg, FnPtrArg, MoveCtorUnsafe, DestructorUnsafe)]
pub struct Dropped {}
impl Dropped {
    pub unsafe fn new(this: *mut Self) {
        this.write(Self {});
    }
    pub unsafe fn copy_from(this: *mut Self, _a0: *const Dropped) {
        this.write(Self {});
    }
    pub unsafe fn move_from(this: *mut Self, _a0: *mut Dropped) {
        this.write(Self {});
    }
    pub unsafe fn destructor(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)).postfix_inc();
    }
}
impl Clone for Dropped {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<Dropped>::uninit();
            Dropped::copy_from(__v.as_mut_ptr(), self as *const Dropped);
            __v.assume_init()
        }
    }
}
impl Default for Dropped {
    fn default() -> Self {
        unsafe {
            {
                let mut __v = ::std::mem::MaybeUninit::<Dropped>::uninit();
                Dropped::new(__v.as_mut_ptr());
                __v.assume_init()
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: Counted = {
        let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
        Counted::new(__v.as_mut_ptr());
        __v.assume_init()
    };
    let mut f: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let c: Counted = {
                let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
                Counted::copy_from(__v.as_mut_ptr(), { &c });
                __v.assume_init()
            };
        },
        || -> i32 {
            return (((c.copies) * (10)) + (c.moves));
        }
    );
    assert!(((unsafe { f.call() }) == (10)));
    let mut g: FnPtr<fn() -> i32> = f.copy_from();
    assert!(((unsafe { g.call() }) == (20)));
    assert!(((unsafe { f.call() }) == (10)));
    let mut h: FnPtr<fn() -> i32> = f.move_from();
    assert!(((unsafe { h.call() }) == (11)));
    let mut returned: i32 = (unsafe {
        lambda_unsafe!(
            {
                let c: Counted = {
                    let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
                    Counted::copy_from(__v.as_mut_ptr(), { &c });
                    __v.assume_init()
                };
            },
            || -> Counted {
                return {
                    let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
                    Counted::copy_from(__v.as_mut_ptr(), { &c });
                    __v.assume_init()
                };
            }
        )
        .call()
    })
    .copies;
    assert!(((returned) == (2)));
    let mut arr: [Counted; 2] = std::array::from_fn::<_, 2, _>(|_| {
        let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
        Counted::new(__v.as_mut_ptr());
        __v.assume_init()
    });
    let mut a: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let arr: [Counted; 2] = std::array::from_fn::<_, 2, _>(|__i: usize| {
                let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
                Counted::copy_from(__v.as_mut_ptr(), { &arr[(__i)] });
                __v.assume_init()
            });
        },
        || -> i32 {
            return ((arr[(0) as usize].copies) + (arr[(1) as usize].copies));
        }
    );
    assert!(((unsafe { a.call() }) == (2)));
    let mut a2: FnPtr<fn() -> i32> = a.copy_from();
    assert!(((unsafe { a2.call() }) == (4)));
    let mut a3: FnPtr<fn() -> i32> = a.move_from();
    assert!(((unsafe { a3.call() }) == (2)));
    {
        let mut m: FnPtr<fn()> = lambda_unsafe!(
            {
                let d: Dropped = {
                    let mut __v = ::std::mem::MaybeUninit::<Dropped>::uninit();
                    Dropped::new(__v.as_mut_ptr());
                    __v.assume_init()
                };
            },
            || {}
        );
        let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe { (*__p).destroy() });
        let mut m2: FnPtr<fn()> = m.move_from();
        let _dtor_m2 = std::mem::DropGuard::new(&raw mut m2, |__p| unsafe { (*__p).destroy() });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)) == (2)));
    {
        let mut k: FnPtr<fn()> = lambda_unsafe!(
            {
                let d: Dropped = {
                    let mut __v = ::std::mem::MaybeUninit::<Dropped>::uninit();
                    Dropped::new(__v.as_mut_ptr());
                    __v.assume_init()
                };
            },
            || {}
        );
        let _dtor_k = std::mem::DropGuard::new(&raw mut k, |__p| unsafe { (*__p).destroy() });
        let mut k2: FnPtr<fn()> = k.copy_from();
        let _dtor_k2 = std::mem::DropGuard::new(&raw mut k2, |__p| unsafe { (*__p).destroy() });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)) == (4)));
    {
        let mut inner: FnPtr<fn()> = lambda_unsafe!(
            {
                let d: Dropped = {
                    let mut __v = ::std::mem::MaybeUninit::<Dropped>::uninit();
                    Dropped::new(__v.as_mut_ptr());
                    __v.assume_init()
                };
            },
            || {}
        );
        let _dtor_inner =
            std::mem::DropGuard::new(&raw mut inner, |__p| unsafe { (*__p).destroy() });
        let mut outer: FnPtr<fn()> = lambda_unsafe!(
            {
                let inner: FnPtr<fn()> = inner.copy_from();
            },
            || {}
        );
        let _dtor_outer =
            std::mem::DropGuard::new(&raw mut outer, |__p| unsafe { (*__p).destroy() });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const drops_0);
}
