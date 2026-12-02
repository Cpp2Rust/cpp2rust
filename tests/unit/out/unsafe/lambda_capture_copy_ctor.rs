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
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct Counted {
    pub copies: i32,
    pub moves: i32,
}
impl Counted {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.copies).write(0);
        (&raw mut self.moves).write(0);
    }
}
impl CopyConstructibleUnsafe for Counted {
    unsafe fn copy_constructor(&mut self, o: *const Counted) {
        (&raw mut self.copies).write((((*o).copies) + (1)));
        (&raw mut self.moves).write((*o).moves);
    }
}
impl MoveConstructibleUnsafe for Counted {
    unsafe fn move_constructor(&mut self, o: *mut Counted) {
        (&raw mut self.copies).write((*o).copies);
        (&raw mut self.moves).write((((*o).moves) + (1)));
    }
}
impl Clone for Counted {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Counted = <Counted>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Counted);
            __v
        }
    }
}
impl DefaultConstructibleUnsafe for Counted {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Counted::construct(&mut *self);
        }
    }
}
impl Default for Counted {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Counted = <Counted>::zero_init();
                Counted::construct(&mut __v);
                __v
            }
        }
    }
}
pub static mut drops_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct Dropped {}
impl Dropped {
    pub unsafe fn construct(&mut self) {}
}
impl CopyConstructibleUnsafe for Dropped {
    unsafe fn copy_constructor(&mut self, _a0: *const Dropped) {}
}
impl MoveConstructibleUnsafe for Dropped {
    unsafe fn move_constructor(&mut self, _a0: *mut Dropped) {}
}
impl DestructibleUnsafe for Dropped {
    unsafe fn destroy(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)).postfix_inc();
    }
}
impl Clone for Dropped {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Dropped = <Dropped>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Dropped);
            __v
        }
    }
}
impl DefaultConstructibleUnsafe for Dropped {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Dropped::construct(&mut *self);
        }
    }
}
impl Default for Dropped {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Dropped = <Dropped>::zero_init();
                Dropped::construct(&mut __v);
                __v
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
    let mut c: Counted = <Counted>::zero_init();
    Counted::construct(&mut c);
    let mut f: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let c: Counted = {
                let mut __v: Counted = <Counted>::zero_init();
                CopyConstructibleUnsafe::copy_constructor(&mut __v, { &c });
                __v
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
    let mut returned: i32 = {
        let mut __tmp_0: Counted = <Counted>::zero_init();
        (*{
            (unsafe {
                lambda_unsafe!(
                    {
                        let c: Counted = {
                            let mut __v: Counted = <Counted>::zero_init();
                            CopyConstructibleUnsafe::copy_constructor(&mut __v, { &c });
                            __v
                        };
                    },
                    |this: *mut Counted| {
                        CopyConstructibleUnsafe::copy_constructor(&mut *this, { &c });
                        return;
                    }
                )
                .call(&mut __tmp_0)
            });
            &mut __tmp_0
        })
        .copies
    };
    assert!(((returned) == (2)));
    let mut arr: [Counted; 2] = std::array::from_fn::<_, 2, _>(|_| {
        let mut __v: Counted = <Counted>::zero_init();
        Counted::construct(&mut __v);
        __v
    });
    let mut a: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let arr: [Counted; 2] = std::array::from_fn::<_, 2, _>(|__i: usize| {
                let mut __v: Counted = <Counted>::zero_init();
                CopyConstructibleUnsafe::copy_constructor(&mut __v, { &arr[(__i)] });
                __v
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
                    let mut __v: Dropped = <Dropped>::zero_init();
                    Dropped::construct(&mut __v);
                    __v
                };
            },
            || {}
        );
        let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
        let mut m2: FnPtr<fn()> = m.move_from();
        let _dtor_m2 = std::mem::DropGuard::new(&raw mut m2, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)) == (2)));
    {
        let mut k: FnPtr<fn()> = lambda_unsafe!(
            {
                let d: Dropped = {
                    let mut __v: Dropped = <Dropped>::zero_init();
                    Dropped::construct(&mut __v);
                    __v
                };
            },
            || {}
        );
        let _dtor_k = std::mem::DropGuard::new(&raw mut k, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
        let mut k2: FnPtr<fn()> = k.copy_from();
        let _dtor_k2 = std::mem::DropGuard::new(&raw mut k2, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)) == (4)));
    {
        let mut inner: FnPtr<fn()> = lambda_unsafe!(
            {
                let d: Dropped = {
                    let mut __v: Dropped = <Dropped>::zero_init();
                    Dropped::construct(&mut __v);
                    __v
                };
            },
            || {}
        );
        let _dtor_inner = std::mem::DropGuard::new(&raw mut inner, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
        let mut outer: FnPtr<fn()> = lambda_unsafe!(
            {
                let inner: FnPtr<fn()> = inner.copy_from();
            },
            || {}
        );
        let _dtor_outer = std::mem::DropGuard::new(&raw mut outer, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const drops_0);
}
