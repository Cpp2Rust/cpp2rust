extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut destroyed_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut last_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn get(this: *const Self) -> i32 {
        return (*this).v;
    }
}
impl DestructibleUnsafe for S {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) = (*this).v;
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Outer {
    #[destroy]
    pub inner: S,
    pub w: i32,
}
pub unsafe fn make_2(__return: *mut S, mut v: i32) {
    __return.write(S { v: v });
    return;
}
pub unsafe fn make_outer_3(__return: *mut Outer) {
    __return.write(Outer {
        inner: S { v: 7 },
        w: 8,
    });
    return;
}
pub unsafe fn use_4(s: *const S) -> i32 {
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (0)));
    return (*s).v;
}
pub unsafe fn value_5(s: *const S) -> i32 {
    return (*s).v;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut __v: S = ZeroInitializationUnsafe::zero_init();
        (unsafe { make_2(&raw mut __v, 1) });
    };
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (1))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    &({
        let mut __v: S = ZeroInitializationUnsafe::zero_init();
        (unsafe { make_2(&raw mut __v, 2) });
    });
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (2))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    let mut x: i32 = {
        let mut __tmp_0: S = ZeroInitializationUnsafe::zero_init();
        (*{
            (unsafe { make_2(&raw mut __tmp_0, 3) });
            &mut __tmp_0
        })
        .v
    };
    assert!(
        (((x) == (3)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (3))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    {
        let mut __tmp_1: S = ZeroInitializationUnsafe::zero_init();
        x = (unsafe {
            S::get(
                &(*{
                    (unsafe { make_2(&raw mut __tmp_1, 4) });
                    &mut __tmp_1
                }),
            )
        })
    };
    assert!(
        (((x) == (4)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (4))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    {
        let mut __tmp_2: Outer = ZeroInitializationUnsafe::zero_init();
        x = (*{
            (unsafe { make_outer_3(&raw mut __tmp_2) });
            &mut __tmp_2
        })
        .inner
        .v
    };
    assert!(
        (((x) == (7)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (7))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    x = S { v: 5 }.v;
    assert!(((x) == (5)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1)));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    x = (unsafe {
        let mut _s: S = ZeroInitializationUnsafe::zero_init();
        (unsafe { make_2(&raw mut _s, 6) });
        use_4(&mut _s)
    });
    assert!(
        (((x) == (6)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (6))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    x = ((unsafe {
        let mut _s: S = S { v: 1 };
        value_5(&mut _s)
    }) + (unsafe {
        let mut _s: S = S { v: 2 };
        value_5(&mut _s)
    }));
    assert!(((x) == (3)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (2)));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    {
        let mut __tmp_3: S = ZeroInitializationUnsafe::zero_init();
        x = (*{
            if ((x) == (3)) {
                (unsafe { make_2(&raw mut __tmp_3, 9) });
            } else {
                (&raw mut __tmp_3).write(S { v: 10 });
            };
            &mut __tmp_3
        })
        .v
    };
    assert!(
        (((x) == (9)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (9))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    {
        let mut __tmp_4: S = ZeroInitializationUnsafe::zero_init();
        (unsafe { make_2(&raw mut __tmp_4, 11) });
        let r: *const S = &mut __tmp_4;
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (0))
                && (((*r).v) == (11))
        );
    }
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (11))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    {
        let mut s: S = S { v: 12 };
        let _dtor_s = std::mem::DropGuard::new(&raw mut s, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        (unsafe {
            let mut _arg0: S = ZeroInitializationUnsafe::zero_init();
            (unsafe { make_2(&raw mut _arg0, 13) });
            assign_unsafe!(s = _arg0)
        });
        assert!(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (13)))
                && ((s.v) == (13))
        );
    }
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (13))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const destroyed_0);
    std::cell::LazyCell::force(&*&raw const last_1);
}
