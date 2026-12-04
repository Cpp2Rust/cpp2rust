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
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default, ConversionsUnsafe,
)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRefUnsafe<MoveOnly >)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRefUnsafe<MoveOnly>) {
        let o = (o.as_ptr() as *mut MoveOnly);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, ConversionsUnsafe)]
#[conversions(move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, RvalueRefUnsafe<ConstMove >)]
#[constructor(constructor_3, RvalueRefUnsafe<Const<ConstMove >>)]
pub struct ConstMove {
    pub mark: i32,
}
impl ConstMove {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mark).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRefUnsafe<ConstMove>) {
        let o = (o.as_ptr() as *mut ConstMove);
        (&raw mut (*this).mark).write((((*o).mark) + (1)));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRefUnsafe<Const<ConstMove>>) {
        let o = (o.as_ptr() as *const ConstMove);
        (&raw mut (*this).mark).write((((*o).mark) + (10)));
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ConstMove = ZeroInitializationUnsafe::zero_init();
                ConstMove::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default, ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<ThrowingMove >>)]
#[constructor(constructor_3, RvalueRefUnsafe<ThrowingMove >)]
pub struct ThrowingMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl ThrowingMove {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<ThrowingMove>>) {
        let o = (o.as_ptr() as *const ThrowingMove);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRefUnsafe<ThrowingMove>) {
        let o = (o.as_ptr() as *mut ThrowingMove);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default, ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<NoexceptMove >>)]
#[constructor(constructor_3, RvalueRefUnsafe<NoexceptMove >)]
pub struct NoexceptMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl NoexceptMove {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<NoexceptMove>>) {
        let o = (o.as_ptr() as *const NoexceptMove);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRefUnsafe<NoexceptMove>) {
        let o = (o.as_ptr() as *mut NoexceptMove);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
pub unsafe fn by_value_0(m: ParameterObjectUnsafe<MoveOnly>) -> i32 {
    let m = (m.as_ptr() as *mut MoveOnly);
    return (*m).v;
}
pub unsafe fn make_1(__return: *mut MoveOnly, mut v: i32) {
    object_unsafe!(m, MoveOnly::constructor_1(v));
    MoveOnly::constructor_3(__return, RvalueRefUnsafe::bind(&mut m));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, MoveOnly::constructor_1(1));
    object_unsafe!(b, MoveOnly::constructor_3(RvalueRefUnsafe::bind(&mut a)));
    assert!(((b.v) == (1)));
    assert!(((a.v) == (0)));
    object_unsafe!(c, MoveOnly::constructor_3(RvalueRefUnsafe::bind(&mut b)));
    assert!(((c.v) == (1)));
    assert!(((b.v) == (0)));
    object_unsafe!(d, MoveOnly::constructor_3(RvalueRefUnsafe::bind(&mut c)));
    assert!(((d.v) == (1)));
    assert!(((c.v) == (0)));
    object_unsafe!(e, MoveOnly, |e| (unsafe { make_1(e, 5,) }));
    assert!(((e.v) == (5)));
    assert!(
        ((unsafe {
            let mut _m: MoveOnly = ZeroInitializationUnsafe::zero_init();
            MoveOnly::constructor_1(&raw mut _m, 6);
            by_value_0(ParameterObjectUnsafe::bind(&mut _m))
        }) == (6))
    );
    assert!(
        ((unsafe {
            let mut _m: MoveOnly = ZeroInitializationUnsafe::zero_init();
            MoveOnly::constructor_3(&raw mut _m, RvalueRefUnsafe::bind(&mut e));
            by_value_0(ParameterObjectUnsafe::bind(&mut _m))
        }) == (5))
    );
    assert!(((e.v) == (0)));
    let mut vec_: Vec<MoveOnly> = Vec::new();
    {
        let mut __tmp_1: MoveOnly = ZeroInitializationUnsafe::zero_init();
        match (({
            MoveOnly::constructor_1(&raw mut __tmp_1, 7);
            &mut __tmp_1
        } as *mut MoveOnly),)
        {
            (__tmp_0,) => vec_.push_moved(__tmp_0),
        }
    };
    object_unsafe!(f, MoveOnly::constructor_1(8));
    vec_.push_moved(&mut f);
    assert!(((vec_[(0_usize)].v) == (7)) && ((vec_[(1_usize)].v) == (8)));
    assert!(((f.v) == (0)));
    object_unsafe!(m, ConstMove::constructor_1());
    object_unsafe!(m1, ConstMove::constructor_2(RvalueRefUnsafe::bind(&mut m)));
    object_unsafe!(cm, ConstMove::constructor_1());
    object_unsafe!(m2, ConstMove::constructor_3(RvalueRefUnsafe::bind(&cm)));
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    object_unsafe!(t, ThrowingMove::constructor_1(1));
    object_unsafe!(t1, ThrowingMove::constructor_2(LvalueRefUnsafe::bind(&t)));
    assert!(((t1.v) == (1)));
    assert!(((t1.copies) == (1)));
    assert!(((t1.moves) == (0)));
    assert!(((t.v) == (1)));
    object_unsafe!(n, NoexceptMove::constructor_1(2));
    object_unsafe!(
        n1,
        NoexceptMove::constructor_3(RvalueRefUnsafe::bind(&mut n))
    );
    assert!(((n1.v) == (2)));
    assert!(((n1.copies) == (0)));
    assert!(((n1.moves) == (1)));
    assert!(((n.v) == (0)));
    object_unsafe!(g, MoveOnly::constructor_1(3));
    object_unsafe!(g1, MoveOnly::constructor_3(RvalueRefUnsafe::bind(&mut g)));
    assert!(((g1.v) == (3)));
    assert!(((g.v) == (0)));
    let mut nv: Vec<NoexceptMove> = Vec::new();
    {
        let mut __tmp_3: NoexceptMove = ZeroInitializationUnsafe::zero_init();
        match (({
            NoexceptMove::constructor_1(&raw mut __tmp_3, 4);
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
