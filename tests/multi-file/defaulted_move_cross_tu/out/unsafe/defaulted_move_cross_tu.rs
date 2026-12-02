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
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
#[cpp_from(i32, construct, value)]
pub struct S {
    pub v: Vec<i32>,
    pub n: [i32; 2],
}
impl S {
    pub unsafe fn construct(&mut self, mut x: i32) {
        (&raw mut self.v).write(vec![x; (x as usize)]);
        (&raw mut self.n).write([x, ((x) + (1))]);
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
pub struct T {
    pub v: Vec<i32>,
}
impl T {
    pub unsafe fn size(&self) -> i32 {
        return ((self.v.len()) as i32);
    }
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.v).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for T {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            T::construct_1(&mut *self);
        }
    }
}
pub unsafe fn sum_0(s: *const S) -> i32 {
    return (((((*s).v.len()) as i32) + ((*s).n[(0) as usize])) + ((*s).n[(1) as usize]));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = <S>::zero_init();
    S::construct(&mut s, { 2 });
    assert!(((unsafe { sum_0(&s,) }) == (7)));
    assert!(((unsafe { shuffle_1(3,) }) == (10)));
    let mut t: T = T {
        v: Vec::from([1, 2]),
    };
    assert!(((unsafe { T::size(&t,) }) == (2)));
    return 0;
}
pub unsafe fn shuffle_1(mut x: i32) -> i32 {
    let mut a: S = <S>::zero_init();
    S::construct(&mut a, { x });
    let mut b: S = <S>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut b, { &mut a });
    assert!(a.v.is_empty());
    let mut c: S = <S>::zero_init();
    S::construct(&mut c, { 1 });
    (unsafe { MoveAssignableUnsafe::move_assign(&mut c, &mut b) });
    assert!(b.v.is_empty());
    let mut t: T = T { v: Vec::from([1]) };
    let mut u: T = <T>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut u, { &mut t });
    let mut w: T = <T>::zero_init();
    T::construct_1(&mut w);
    (unsafe { MoveAssignableUnsafe::move_assign(&mut w, &mut u) });
    assert!(
        (((unsafe { T::size(&t,) }) == (0)) && ((unsafe { T::size(&u,) }) == (0)))
            && ((unsafe { T::size(&w,) }) == (1))
    );
    return (unsafe { sum_0(&c) });
}
pub unsafe fn __cpp2rust_init_globals() {}
