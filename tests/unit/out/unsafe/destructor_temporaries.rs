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
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe, Default)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn get(&self) -> i32 {
        return self.v;
    }
}
impl DestructibleUnsafe for S {
    unsafe fn destroy(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) = self.v;
    }
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe, Default,
)]
pub struct Outer {
    #[destroy]
    pub inner: S,
    pub w: i32,
}
pub unsafe fn make_2(this: *mut S, mut v: i32) {
    this.write(S { v: v });
    return;
}
pub unsafe fn make_outer_3(this: *mut Outer) {
    this.write(Outer {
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
        let mut __v: S = <S>::zero_init();
        (unsafe { make_2(&mut __v, 1) });
        __v
    };
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (1))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    &({
        let mut __v: S = <S>::zero_init();
        (unsafe { make_2(&mut __v, 2) });
        __v
    });
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (2))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    let mut x: i32 = {
        let mut __v: S = <S>::zero_init();
        (unsafe { make_2(&mut __v, 3) });
        __v
    }
    .v;
    assert!(
        (((x) == (3)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (3))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    x = (unsafe {
        S::get(&{
            let mut __v: S = <S>::zero_init();
            (unsafe { make_2(&mut __v, 4) });
            __v
        })
    });
    assert!(
        (((x) == (4)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (4))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    x = {
        let mut __v: Outer = <Outer>::zero_init();
        (unsafe { make_outer_3(&mut __v) });
        __v
    }
    .inner
    .v;
    assert!(
        (((x) == (7)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (7))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    x = S { v: 5 }.v;
    assert!(((x) == (5)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1)));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    x = (unsafe {
        let mut _s: S = {
            let mut __v: S = <S>::zero_init();
            (unsafe { make_2(&mut __v, 6) });
            __v
        };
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
    x = (if ((x) == (3)) {
        {
            let mut __v: S = <S>::zero_init();
            (unsafe { make_2(&mut __v, 9) });
            __v
        }
    } else {
        S { v: 10 }
    })
    .v;
    assert!(
        (((x) == (9)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (9))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    {
        let mut __tmp_0: S = {
            let mut __v: S = <S>::zero_init();
            (unsafe { make_2(&mut __v, 11) });
            __v
        };
        let r: *const S = &mut __tmp_0;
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
            DestructibleUnsafe::destroy(&mut *__p)
        });
        s = {
            let mut __v: S = <S>::zero_init();
            (unsafe { make_2(&mut __v, 13) });
            __v
        };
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
