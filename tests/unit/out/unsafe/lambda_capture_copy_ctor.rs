extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<Counted >>)]
#[constructor(constructor_3, RvalueRefUnsafe<Counted >)]
pub struct Counted {
    pub copies: i32,
    pub moves: i32,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<Counted>>) {
        let o = (o.as_ptr() as *const Counted);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRefUnsafe<Counted>) {
        let o = (o.as_ptr() as *mut Counted);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
    }
}
impl Default for Counted {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Counted = ZeroInitializationUnsafe::zero_init();
                Counted::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut drops_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<Dropped >>)]
#[constructor(constructor_3, RvalueRefUnsafe<Dropped >)]
pub struct Dropped {}
impl Dropped {
    pub unsafe fn constructor_1(this: *mut Self) {}
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRefUnsafe<Const<Dropped>>) {
        let _a0 = (_a0.as_ptr() as *const Dropped);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRefUnsafe<Dropped>) {
        let _a0 = (_a0.as_ptr() as *mut Dropped);
    }
}
impl DestructibleUnsafe for Dropped {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)).postfix_inc();
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(c, Counted::constructor_1());
    let mut f: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let c: Counted = {
                let mut __v: Counted = ZeroInitializationUnsafe::zero_init();
                Counted::constructor_2(&raw mut __v, LvalueRefUnsafe::bind(&c));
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
        let mut __tmp_0: Counted = ZeroInitializationUnsafe::zero_init();
        (*{
            (unsafe {
                lambda_unsafe!(
                    {
                        let c: Counted = {
                            let mut __v: Counted = ZeroInitializationUnsafe::zero_init();
                            Counted::constructor_2(&raw mut __v, LvalueRefUnsafe::bind(&c));
                            __v
                        };
                    },
                    |__return: *mut Counted| {
                        Counted::constructor_2(__return, LvalueRefUnsafe::bind(&c));
                        return;
                    }
                )
                .call(&raw mut __tmp_0)
            });
            &mut __tmp_0
        })
        .copies
    };
    assert!(((returned) == (2)));
    let mut arr: [Counted; 2] = ZeroInitializationUnsafe::zero_init();
    for __tmp_1 in 0..2 {
        Counted::constructor_1(&raw mut (*&raw mut arr)[__tmp_1]);
    }
    let mut a: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let arr: [Counted; 2] = {
                let mut __v: [Counted; 2] = ZeroInitializationUnsafe::zero_init();
                for __tmp_2 in 0..2 {
                    Counted::constructor_2(
                        &raw mut (*&raw mut __v)[__tmp_2],
                        LvalueRefUnsafe::bind(&arr[(__tmp_2)]),
                    );
                }
                __v
            };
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
                    let mut __v: Dropped = ZeroInitializationUnsafe::zero_init();
                    Dropped::constructor_1(&raw mut __v);
                    __v
                };
            },
            || {}
        );
        let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        let mut m2: FnPtr<fn()> = m.move_from();
        let _dtor_m2 = std::mem::DropGuard::new(&raw mut m2, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)) == (2)));
    {
        let mut k: FnPtr<fn()> = lambda_unsafe!(
            {
                let d: Dropped = {
                    let mut __v: Dropped = ZeroInitializationUnsafe::zero_init();
                    Dropped::constructor_1(&raw mut __v);
                    __v
                };
            },
            || {}
        );
        let _dtor_k = std::mem::DropGuard::new(&raw mut k, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        let mut k2: FnPtr<fn()> = k.copy_from();
        let _dtor_k2 = std::mem::DropGuard::new(&raw mut k2, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)) == (4)));
    {
        let mut inner: FnPtr<fn()> = lambda_unsafe!(
            {
                let d: Dropped = {
                    let mut __v: Dropped = ZeroInitializationUnsafe::zero_init();
                    Dropped::constructor_1(&raw mut __v);
                    __v
                };
            },
            || {}
        );
        let _dtor_inner = std::mem::DropGuard::new(&raw mut inner, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        let mut outer: FnPtr<fn()> = lambda_unsafe!(
            {
                let inner: FnPtr<fn()> = inner.copy_from();
            },
            || {}
        );
        let _dtor_outer = std::mem::DropGuard::new(&raw mut outer, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const drops_0);
}
