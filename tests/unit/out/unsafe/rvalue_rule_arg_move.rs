extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign, move_assign)]
pub struct Elem {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Elem {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<Elem> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Elem {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Elem as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Elem> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Elem {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Elem as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Elem> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Elem {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<Elem>>,)) {
        let o = (o.as_ptr() as *const Elem);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Elem {}
impl ConvertibleToUnsafe<Elem> for LvalueRefUnsafe<Const<Elem>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Elem {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<Elem>,)) {
        let o = (o.as_ptr() as *mut Elem);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
impl MoveConstructibleUnsafe for Elem {}
impl ConvertibleToUnsafe<Elem> for RvalueRefUnsafe<Elem> {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: Vec<Elem> = Vec::new();
    if 4_usize > v.capacity() as usize {
        let len_0 = v.len();
        v.reserve_exact(4_usize - len_0 as usize);
    };
    object_unsafe!(a, Elem, (i32,), (1,));
    object_unsafe!(b, Elem, (i32,), (2,));
    {
        let pos = <UnsafeRandomAccessIterator<Elem>>::from(v.end())
            .iter_distance(&UnsafeRandomAccessIterator::Vec(v.as_mut_ptr()))
            as usize;
        UnsafeRandomAccessIterator::Vec(v.insert_mut(pos, move_constructed_unsafe(&mut *&mut a)))
    };
    {
        let pos = <UnsafeRandomAccessIterator<Elem>>::from(v.end())
            .iter_distance(&UnsafeRandomAccessIterator::Vec(v.as_mut_ptr()))
            as usize;
        UnsafeRandomAccessIterator::Vec(v.insert_mut(pos, copy_constructed_unsafe(&mut b)))
    };
    let mut ok: bool = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (1)))
        && ((v[(0_usize)].v) == (1)))
        && ((v[(1_usize)].v) == (2));
    let mut pa: *mut Elem = (&mut a as *mut Elem);
    (unsafe {
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)),
            ((*pa).v),
        )
    });
    return if ok { 0 } else { 1 };
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}
