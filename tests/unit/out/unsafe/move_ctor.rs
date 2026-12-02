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
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl MoveConstructibleUnsafe for MoveOnly {
    unsafe fn move_constructor(&mut self, o: *mut MoveOnly) {
        (&raw mut self.v).write((*o).v);
        (*o).v = 0;
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct ConstMove {
    pub mark: i32,
}
impl ConstMove {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.mark).write(0);
    }
    pub unsafe fn construct_1(&mut self, o: *mut ConstMove) {
        (&raw mut self.mark).write((((*o).mark) + (1)));
    }
    pub unsafe fn construct_2(&mut self, o: *const ConstMove) {
        (&raw mut self.mark).write((((*o).mark) + (10)));
    }
}
impl DefaultConstructibleUnsafe for ConstMove {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            ConstMove::construct(&mut *self);
        }
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ConstMove = <ConstMove>::zero_init();
                ConstMove::construct(&mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    DefaultConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct ThrowingMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl ThrowingMove {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
        (&raw mut self.copies).write(0);
        (&raw mut self.moves).write(0);
    }
}
impl CopyConstructibleUnsafe for ThrowingMove {
    unsafe fn copy_constructor(&mut self, o: *const ThrowingMove) {
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((((*o).copies) + (1)));
        (&raw mut self.moves).write((*o).moves);
    }
}
impl MoveConstructibleUnsafe for ThrowingMove {
    unsafe fn move_constructor(&mut self, o: *mut ThrowingMove) {
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((*o).copies);
        (&raw mut self.moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
impl Clone for ThrowingMove {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: ThrowingMove = <ThrowingMove>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const ThrowingMove);
            __v
        }
    }
}
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    DefaultConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct NoexceptMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl NoexceptMove {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
        (&raw mut self.copies).write(0);
        (&raw mut self.moves).write(0);
    }
}
impl CopyConstructibleUnsafe for NoexceptMove {
    unsafe fn copy_constructor(&mut self, o: *const NoexceptMove) {
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((((*o).copies) + (1)));
        (&raw mut self.moves).write((*o).moves);
    }
}
impl MoveConstructibleUnsafe for NoexceptMove {
    unsafe fn move_constructor(&mut self, o: *mut NoexceptMove) {
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((*o).copies);
        (&raw mut self.moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
impl Clone for NoexceptMove {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: NoexceptMove = <NoexceptMove>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const NoexceptMove);
            __v
        }
    }
}
pub unsafe fn by_value_0(mut m: MoveOnly) -> i32 {
    return m.v;
}
pub unsafe fn make_1(this: *mut MoveOnly, mut v: i32) {
    let mut m: MoveOnly = <MoveOnly>::zero_init();
    MoveOnly::construct(&mut m, { v });
    MoveConstructibleUnsafe::move_constructor(&mut *this, { &mut m });
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: MoveOnly = <MoveOnly>::zero_init();
    MoveOnly::construct(&mut a, { 1 });
    let mut b: MoveOnly = <MoveOnly>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut b, { &mut a });
    assert!(((b.v) == (1)));
    assert!(((a.v) == (0)));
    let mut c: MoveOnly = <MoveOnly>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut c, { &mut b });
    assert!(((c.v) == (1)));
    assert!(((b.v) == (0)));
    let mut d: MoveOnly = <MoveOnly>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut d, { &mut c });
    assert!(((d.v) == (1)));
    assert!(((c.v) == (0)));
    let mut e: MoveOnly = <MoveOnly>::zero_init();
    (unsafe { make_1(&mut e, 5) });
    assert!(((e.v) == (5)));
    assert!(
        ((unsafe {
            by_value_0({
                let mut __v: MoveOnly = <MoveOnly>::zero_init();
                MoveOnly::construct(&mut __v, { 6 });
                __v
            })
        }) == (6))
    );
    assert!(
        ((unsafe {
            by_value_0({
                let mut __v: MoveOnly = <MoveOnly>::zero_init();
                MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut e });
                __v
            })
        }) == (5))
    );
    assert!(((e.v) == (0)));
    let mut vec_: Vec<MoveOnly> = Vec::new();
    {
        let __a1 = {
            let mut __v: MoveOnly = <MoveOnly>::zero_init();
            MoveOnly::construct(&mut __v, { 7 });
            __v
        };
        vec_.push(__a1)
    };
    let mut f: MoveOnly = <MoveOnly>::zero_init();
    MoveOnly::construct(&mut f, { 8 });
    {
        let __a1 = {
            let mut __v: MoveOnly = <MoveOnly>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut f });
            __v
        };
        vec_.push(__a1)
    };
    assert!(((vec_[(0_usize)].v) == (7)) && ((vec_[(1_usize)].v) == (8)));
    assert!(((f.v) == (0)));
    let mut m: ConstMove = <ConstMove>::zero_init();
    ConstMove::construct(&mut m);
    let mut m1: ConstMove = <ConstMove>::zero_init();
    ConstMove::construct_1(&mut m1, { &mut m });
    let mut cm: ConstMove = <ConstMove>::zero_init();
    ConstMove::construct(&mut cm);
    let mut m2: ConstMove = <ConstMove>::zero_init();
    ConstMove::construct_2(&mut m2, { &cm });
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    let mut t: ThrowingMove = <ThrowingMove>::zero_init();
    ThrowingMove::construct(&mut t, { 1 });
    let mut t1: ThrowingMove = <ThrowingMove>::zero_init();
    CopyConstructibleUnsafe::copy_constructor(&mut t1, { &t });
    assert!(((t1.v) == (1)));
    assert!(((t1.copies) == (1)));
    assert!(((t1.moves) == (0)));
    assert!(((t.v) == (1)));
    let mut n: NoexceptMove = <NoexceptMove>::zero_init();
    NoexceptMove::construct(&mut n, { 2 });
    let mut n1: NoexceptMove = <NoexceptMove>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut n1, { &mut n });
    assert!(((n1.v) == (2)));
    assert!(((n1.copies) == (0)));
    assert!(((n1.moves) == (1)));
    assert!(((n.v) == (0)));
    let mut g: MoveOnly = <MoveOnly>::zero_init();
    MoveOnly::construct(&mut g, { 3 });
    let mut g1: MoveOnly = <MoveOnly>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut g1, { &mut g });
    assert!(((g1.v) == (3)));
    assert!(((g.v) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
