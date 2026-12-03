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
    FnPtrArg, ZeroInitializationUnsafe, ConstructibleFromUnsafe, DefaultInitializableUnsafe, Default,
)]
#[constructible_from(i32, construct, value)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for MoveOnly {
    unsafe fn constructor(&mut self, (o,): (RvalueRefUnsafe<MoveOnly>,)) {
        let o = (o.as_ptr() as *mut MoveOnly);
        (&raw mut self.v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for MoveOnly {}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct ConstMove {
    pub mark: i32,
}
impl ConstMove {
    pub unsafe fn construct_1(&mut self, o: *mut ConstMove) {
        (&raw mut self.mark).write((((*o).mark) + (1)));
    }
    pub unsafe fn construct_2(&mut self, o: *const ConstMove) {
        (&raw mut self.mark).write((((*o).mark) + (10)));
    }
}
impl ConstructibleFromUnsafe<()> for ConstMove {
    unsafe fn constructor(&mut self, _: ()) {
        (&raw mut self.mark).write(0);
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ConstMove = <ConstMove>::zero_init();
                <ConstMove as ConstructibleFromUnsafe<()>>::constructor(&mut __v, ());
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, ConstructibleFromUnsafe, DefaultInitializableUnsafe, Default,
)]
#[constructible_from(i32, construct, value)]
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
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for ThrowingMove {
    unsafe fn constructor(&mut self, (o,): (LvalueRefUnsafe<Const<ThrowingMove>>,)) {
        let o = (o.as_ptr() as *const ThrowingMove);
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((((*o).copies) + (1)));
        (&raw mut self.moves).write((*o).moves);
    }
}
impl CopyConstructibleUnsafe for ThrowingMove {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for ThrowingMove {
    unsafe fn constructor(&mut self, (o,): (RvalueRefUnsafe<ThrowingMove>,)) {
        let o = (o.as_ptr() as *mut ThrowingMove);
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((*o).copies);
        (&raw mut self.moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for ThrowingMove {}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, ConstructibleFromUnsafe, DefaultInitializableUnsafe, Default,
)]
#[constructible_from(i32, construct, value)]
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
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for NoexceptMove {
    unsafe fn constructor(&mut self, (o,): (LvalueRefUnsafe<Const<NoexceptMove>>,)) {
        let o = (o.as_ptr() as *const NoexceptMove);
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((((*o).copies) + (1)));
        (&raw mut self.moves).write((*o).moves);
    }
}
impl CopyConstructibleUnsafe for NoexceptMove {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for NoexceptMove {
    unsafe fn constructor(&mut self, (o,): (RvalueRefUnsafe<NoexceptMove>,)) {
        let o = (o.as_ptr() as *mut NoexceptMove);
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((*o).copies);
        (&raw mut self.moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for NoexceptMove {}
pub unsafe fn by_value_0(m: *mut MoveOnly) -> i32 {
    return (*m).v;
}
pub unsafe fn make_1(this: *mut MoveOnly, mut v: i32) {
    object_unsafe!(m, MoveOnly(v));
    <MoveOnly as ConstructibleFromUnsafe<(RvalueRefUnsafe<MoveOnly>,)>>::constructor(
        &mut *this,
        (RvalueRefUnsafe::bind(&mut m),),
    );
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
    object_unsafe!(b, MoveOnly, RvalueRefUnsafe::bind(&mut a));
    assert!(((b.v) == (1)));
    assert!(((a.v) == (0)));
    object_unsafe!(c, MoveOnly, RvalueRefUnsafe::bind(&mut b));
    assert!(((c.v) == (1)));
    assert!(((b.v) == (0)));
    object_unsafe!(d, MoveOnly, RvalueRefUnsafe::bind(&mut c));
    assert!(((d.v) == (1)));
    assert!(((c.v) == (0)));
    object_unsafe!(e, MoveOnly, |e| (unsafe { make_1(e, 5,) }));
    assert!(((e.v) == (5)));
    assert!(
        ((unsafe {
            let mut _m: MoveOnly = <MoveOnly>::zero_init();
            MoveOnly::construct(&mut _m, 6);
            by_value_0(&mut _m)
        }) == (6))
    );
    assert!(
        ((unsafe {
            let mut _m: MoveOnly = <MoveOnly>::zero_init();
            <MoveOnly as ConstructibleFromUnsafe<(RvalueRefUnsafe<MoveOnly>,)>>::constructor(
                &mut _m,
                (RvalueRefUnsafe::bind(&mut e),),
            );
            by_value_0(&mut _m)
        }) == (5))
    );
    assert!(((e.v) == (0)));
    let mut vec_: Vec<MoveOnly> = Vec::new();
    {
        let mut __tmp_1: MoveOnly = <MoveOnly>::zero_init();
        match (({
            MoveOnly::construct(&mut __tmp_1, 7);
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
    object_unsafe!(t1, ThrowingMove, LvalueRefUnsafe::bind(&t));
    assert!(((t1.v) == (1)));
    assert!(((t1.copies) == (1)));
    assert!(((t1.moves) == (0)));
    assert!(((t.v) == (1)));
    object_unsafe!(n, NoexceptMove(2));
    object_unsafe!(n1, NoexceptMove, RvalueRefUnsafe::bind(&mut n));
    assert!(((n1.v) == (2)));
    assert!(((n1.copies) == (0)));
    assert!(((n1.moves) == (1)));
    assert!(((n.v) == (0)));
    object_unsafe!(g, MoveOnly(3));
    object_unsafe!(g1, MoveOnly, RvalueRefUnsafe::bind(&mut g));
    assert!(((g1.v) == (3)));
    assert!(((g.v) == (0)));
    let mut nv: Vec<NoexceptMove> = Vec::new();
    {
        let mut __tmp_3: NoexceptMove = <NoexceptMove>::zero_init();
        match (({
            NoexceptMove::construct(&mut __tmp_3, 4);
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
