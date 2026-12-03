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
    FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DefaultInitializableUnsafe, Default,
)]
#[cpp_from(i32, construct, value)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn construct(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
impl MoveConstructibleUnsafe for MoveOnly {
    unsafe fn move_constructor(this: *mut Self, o: *mut MoveOnly) {
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct ConstMove {
    pub mark: i32,
}
impl ConstMove {
    pub unsafe fn construct_1(this: *mut Self, o: *mut ConstMove) {
        (&raw mut (*this).mark).write((((*o).mark) + (1)));
    }
    pub unsafe fn construct_2(this: *mut Self, o: *const ConstMove) {
        (&raw mut (*this).mark).write((((*o).mark) + (10)));
    }
}
impl DefaultConstructibleUnsafe for ConstMove {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).mark).write(0);
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ConstMove = <ConstMove>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DefaultInitializableUnsafe, Default,
)]
#[cpp_from(i32, construct, value)]
pub struct ThrowingMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl ThrowingMove {
    pub unsafe fn construct(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
}
impl CopyConstructibleUnsafe for ThrowingMove {
    unsafe fn copy_constructor(this: *mut Self, o: *const ThrowingMove) {
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
}
impl MoveConstructibleUnsafe for ThrowingMove {
    unsafe fn move_constructor(this: *mut Self, o: *mut ThrowingMove) {
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DefaultInitializableUnsafe, Default,
)]
#[cpp_from(i32, construct, value)]
pub struct NoexceptMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl NoexceptMove {
    pub unsafe fn construct(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
}
impl CopyConstructibleUnsafe for NoexceptMove {
    unsafe fn copy_constructor(this: *mut Self, o: *const NoexceptMove) {
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
}
impl MoveConstructibleUnsafe for NoexceptMove {
    unsafe fn move_constructor(this: *mut Self, o: *mut NoexceptMove) {
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
pub unsafe fn by_value_0(m: *mut MoveOnly) -> i32 {
    return (*m).v;
}
pub unsafe fn make_1(__return: *mut MoveOnly, mut v: i32) {
    object_unsafe!(m, MoveOnly(v));
    ConstructFromUnsafe::construct_from(__return, Moved(&mut m));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, MoveOnly(1));
    object_unsafe!(b, MoveOnly, Moved(&mut a));
    assert!(((b.v) == (1)));
    assert!(((a.v) == (0)));
    object_unsafe!(c, MoveOnly, Moved(&mut b));
    assert!(((c.v) == (1)));
    assert!(((b.v) == (0)));
    object_unsafe!(d, MoveOnly, Moved(&mut c));
    assert!(((d.v) == (1)));
    assert!(((c.v) == (0)));
    object_unsafe!(e, MoveOnly, |e| (unsafe { make_1(e, 5,) }));
    assert!(((e.v) == (5)));
    assert!(
        ((unsafe {
            let mut _m: MoveOnly = <MoveOnly>::zero_init();
            MoveOnly::construct(&raw mut _m, 6);
            by_value_0(&mut _m)
        }) == (6))
    );
    assert!(
        ((unsafe {
            let mut _m: MoveOnly = <MoveOnly>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _m, Moved(&mut e));
            by_value_0(&mut _m)
        }) == (5))
    );
    assert!(((e.v) == (0)));
    let mut vec_: Vec<MoveOnly> = Vec::new();
    {
        let mut __tmp_1: MoveOnly = <MoveOnly>::zero_init();
        match (({
            MoveOnly::construct(&raw mut __tmp_1, 7);
            &mut __tmp_1
        } as *mut MoveOnly),)
        {
            (__tmp_0,) => vec_.push_moved(__tmp_0),
        }
    };
    object_unsafe!(f, MoveOnly(8));
    vec_.push_moved(&mut f);
    assert!(((vec_[(0_usize)].v) == (7)) && ((vec_[(1_usize)].v) == (8)));
    assert!(((f.v) == (0)));
    object_unsafe!(m, ConstMove);
    object_unsafe!(m1, ConstMove::construct_1(&mut m));
    object_unsafe!(cm, ConstMove);
    object_unsafe!(m2, ConstMove::construct_2(&cm));
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    object_unsafe!(t, ThrowingMove(1));
    object_unsafe!(t1, ThrowingMove, &t);
    assert!(((t1.v) == (1)));
    assert!(((t1.copies) == (1)));
    assert!(((t1.moves) == (0)));
    assert!(((t.v) == (1)));
    object_unsafe!(n, NoexceptMove(2));
    object_unsafe!(n1, NoexceptMove, Moved(&mut n));
    assert!(((n1.v) == (2)));
    assert!(((n1.copies) == (0)));
    assert!(((n1.moves) == (1)));
    assert!(((n.v) == (0)));
    object_unsafe!(g, MoveOnly(3));
    object_unsafe!(g1, MoveOnly, Moved(&mut g));
    assert!(((g1.v) == (3)));
    assert!(((g.v) == (0)));
    let mut nv: Vec<NoexceptMove> = Vec::new();
    {
        let mut __tmp_3: NoexceptMove = <NoexceptMove>::zero_init();
        match (({
            NoexceptMove::construct(&raw mut __tmp_3, 4);
            &mut __tmp_3
        } as *mut NoexceptMove),)
        {
            (__tmp_2,) => nv.push_moved(__tmp_2),
        }
    };
    assert!(
        (((nv[(0_usize)].v) == (4)) && ((nv[(0_usize)].moves) == (1)))
            && ((nv[(0_usize)].copies) == (0))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
