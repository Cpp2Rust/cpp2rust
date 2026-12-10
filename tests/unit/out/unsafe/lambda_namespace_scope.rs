#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut counter_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut counter_0))
        });
        __static
    }
});
pub static mut inc_1: std::cell::LazyCell<FnPtr<fn(i32) -> i32>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: FnPtr<fn(i32) -> i32> =
                FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                    unsafe {
                        return ((x) + (1));
                    }
                });
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut inc_1))
            });
            __static
        }
    });
pub static mut bump_2: std::cell::LazyCell<FnPtr<fn() -> i32>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
                unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0)).postfix_inc();
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0));
                }
            });
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut bump_2))
            });
            __static
        }
    });
pub unsafe fn apply_3(mut f: FnPtr<fn(i32) -> i32>, mut x: i32) -> i32 {
    return f.call(x);
}
pub unsafe fn by_ref_4(v: *const i32) -> i32 {
    return ((*v) * (2));
}
pub static mut twice_next_5: std::cell::LazyCell<FnPtr<fn(i32) -> i32>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: FnPtr<fn(i32) -> i32> =
                FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                    unsafe {
                        return {
                            temporary!(__tmp_0: i32  = ZeroInitialization::zero_init());
                            ({
                                temporary!(__tmp_0 = ((x) + (1)));
                                by_ref_4(&mut __tmp_0)
                            })
                        };
                    }
                });
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut twice_next_5))
            });
            __static
        }
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut inc_1)).call(41,)) == (42)));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut bump_2)).call();
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut bump_2)).call()) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0)) == (2)));
    assert!(
        ((apply_3(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut inc_1)).copy_from(),
            1,
        )) == (2))
    );
    let mut copy: FnPtr<fn(i32) -> i32> =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut inc_1)).copy_from();
    assert!(((copy.call(9,)) == (10)));
    let mut fp: Option<unsafe fn(i32) -> i32> = Some(|mut x: i32| -> i32 {
        unsafe {
            return ((x) + (1));
        }
    });
    assert!((((fp).unwrap()(-1_i32,)) == (0)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut twice_next_5)).call(4,)) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const counter_0);
    std::cell::LazyCell::force(&*&raw const inc_1);
    std::cell::LazyCell::force(&*&raw const bump_2);
    std::cell::LazyCell::force(&*&raw const twice_next_5);
}
