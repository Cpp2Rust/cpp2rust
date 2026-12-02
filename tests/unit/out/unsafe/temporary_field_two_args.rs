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
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
pub struct Inner {
    pub values: Vec<i32>,
}
impl Inner {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.values).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for Inner {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Inner::construct_1(&mut *self);
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
pub struct Outer {
    pub values: Vec<i32>,
    pub inner: Inner,
}
impl Outer {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.values).write(Vec::new());
        Inner::construct_1(&mut self.inner);
    }
}
impl DefaultConstructibleUnsafe for Outer {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Outer::construct_1(&mut *self);
        }
    }
}
pub unsafe fn make_0(this: *mut Outer) {
    this.write(Outer {
        values: Vec::from([1, 2, 3]),
        inner: Inner {
            values: Vec::from([4, 5, 6]),
        },
    });
    return;
}
pub unsafe fn two_1(a: *const Vec<i32>, b: *const Vec<i32>) -> i32 {
    return (((&(*a))[(0_usize)]) + ((&(*b))[(2_usize)]));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut __tmp_0: Outer = <Outer>::zero_init();
        let mut __tmp_1: Outer = <Outer>::zero_init();
        (unsafe {
            libc::printf(
                c"%d\n".as_ptr() as *const libc::c_char,
                (unsafe {
                    let _a: *const Vec<i32> = &(*{
                        (unsafe { make_0(&mut __tmp_0) });
                        &mut __tmp_0
                    })
                    .values;
                    let _b: *const Vec<i32> = &(*{
                        (unsafe { make_0(&mut __tmp_1) });
                        &mut __tmp_1
                    })
                    .inner
                    .values;
                    two_1(_a, _b)
                }),
            )
        })
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
