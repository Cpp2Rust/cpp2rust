extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DestructibleUnsafe, Default)]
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
pub unsafe fn make_1(mut v: i32) -> MoveOnly {
    let mut m: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut __v, { v });
        __v
    };
    return {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut m });
        __v
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut __v, { 1 });
        __v
    };
    let mut b: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut a });
        __v
    };
    assert!(((b.v) == (1)));
    assert!(((a.v) == (0)));
    let mut c: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut b });
        __v
    };
    assert!(((c.v) == (1)));
    assert!(((b.v) == (0)));
    let mut d: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut c });
        __v
    };
    assert!(((d.v) == (1)));
    assert!(((c.v) == (0)));
    let mut e: MoveOnly = (unsafe { make_1(5) });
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
    let mut f: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut __v, { 8 });
        __v
    };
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
    let mut m: ConstMove = {
        let mut __v: ConstMove = <ConstMove>::zero_init();
        ConstMove::construct(&mut __v);
        __v
    };
    let mut m1: ConstMove = {
        let mut __v: ConstMove = <ConstMove>::zero_init();
        ConstMove::construct_1(&mut __v, { &mut m });
        __v
    };
    let cm: ConstMove = {
        let mut __v: ConstMove = <ConstMove>::zero_init();
        ConstMove::construct(&mut __v);
        __v
    };
    let mut m2: ConstMove = {
        let mut __v: ConstMove = <ConstMove>::zero_init();
        ConstMove::construct_2(&mut __v, { &cm });
        __v
    };
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    let mut t: ThrowingMove = {
        let mut __v: ThrowingMove = <ThrowingMove>::zero_init();
        ThrowingMove::construct(&mut __v, { 1 });
        __v
    };
    let mut t1: ThrowingMove = {
        let mut __v: ThrowingMove = <ThrowingMove>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &t });
        __v
    };
    assert!(((t1.v) == (1)));
    assert!(((t1.copies) == (1)));
    assert!(((t1.moves) == (0)));
    assert!(((t.v) == (1)));
    let mut n: NoexceptMove = {
        let mut __v: NoexceptMove = <NoexceptMove>::zero_init();
        NoexceptMove::construct(&mut __v, { 2 });
        __v
    };
    let mut n1: NoexceptMove = {
        let mut __v: NoexceptMove = <NoexceptMove>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut n });
        __v
    };
    assert!(((n1.v) == (2)));
    assert!(((n1.copies) == (0)));
    assert!(((n1.moves) == (1)));
    assert!(((n.v) == (0)));
    let mut g: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveOnly::construct(&mut __v, { 3 });
        __v
    };
    let mut g1: MoveOnly = {
        let mut __v: MoveOnly = <MoveOnly>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut g });
        __v
    };
    assert!(((g1.v) == (3)));
    assert!(((g.v) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
