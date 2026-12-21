#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn identity_0(mut x: i32) -> i32 {
    return x;
}
pub unsafe fn swap_by_ptr_1(mut a: *mut i32, mut b: *mut i32) {
    let mut tmp: i32 = (*a);
    (*a) = (*b);
    (*b) = tmp;
}
pub unsafe fn swap_by_ref_2(a: LvalueRef<i32>, b: LvalueRef<i32>) {
    let a = (a.as_ptr() as *mut i32);
    let b = (b.as_ptr() as *mut i32);
    let mut tmp: i32 = (*a);
    (*a) = (*b);
    (*b) = tmp;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 0;
    write!((*libcc2rs::cout_unsafe()), "{:}\n", x,);
    let mut a: i32 = 1;
    let mut b: i32 = identity_0(a);
    write!((*libcc2rs::cout_unsafe()), "{:}\n", b,);
    let mut c: i32 = 2;
    let mut p: *mut i32 = (&mut c as *mut i32);
    write!((*libcc2rs::cout_unsafe()), "{:}\n", (*p),);
    let mut d: i32 = 3;
    let mut e: i32 = 4;
    swap_by_ptr_1((&mut d as *mut i32), (&mut e as *mut i32));
    let mut f: i32 = 4;
    let mut g: i32 = 5;
    swap_by_ref_2(LvalueRef::bind(&mut f), LvalueRef::bind(&mut g));
    let mut h: *mut i32 = (Box::leak(Box::new(6)) as *mut i32);
    write!((*libcc2rs::cout_unsafe()), "{:}\n", (*h),);
    {
        let __p = h;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut i: *mut i32 = Box::leak(Box::new([7, 8, 0_i32])).as_mut_ptr();
    write!(
        (*libcc2rs::cout_unsafe()),
        "{:} {:}\n",
        (*i.offset((0) as isize)),
        (*i.offset((1) as isize)),
    );
    {
        let __p = i;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<i32>(),
            )))
        }
    };
    swap_by_ptr_1(
        (Box::leak(Box::new(7)) as *mut i32),
        (Box::leak(Box::new(8)) as *mut i32),
    );
    swap_by_ptr_1(
        (Box::leak(Box::new(7)) as *mut i32).offset((0) as isize),
        (Box::leak(Box::new(8)) as *mut i32).offset((0) as isize),
    );
    swap_by_ref_2(
        LvalueRef::bind(&mut (*(Box::leak(Box::new(9)) as *mut i32))),
        LvalueRef::bind(&mut (*(Box::leak(Box::new(10)) as *mut i32))),
    );
    swap_by_ref_2(
        LvalueRef::bind(&mut (*(Box::leak(Box::new(9)) as *mut i32).offset((0) as isize))),
        LvalueRef::bind(&mut (*(Box::leak(Box::new(10)) as *mut i32).offset((0) as isize))),
    );
    let mut j: Option<Box<i32>> = Some(Box::from_raw((Box::leak(Box::new(11)) as *mut i32)));
    let _dtor_j = std::mem::DropGuard::new(&raw mut j, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut k: *mut i32 = (j)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    write!((*libcc2rs::cout_unsafe()), "{:}\n", (*k),);
    let mut l: Option<Box<i32>> = {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<i32>::zero_init());
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (<RvalueRef<i32>>::bind(temporary!(__tmp_0 = 11)),),
            );
            Some(__value)
        }
    };
    let _dtor_l = std::mem::DropGuard::new(&raw mut l, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut m: *mut i32 = (l)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    write!((*libcc2rs::cout_unsafe()), "{:}\n", (*m),);
    assert!(((c) == (2)));
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for i32 {
    unsafe fn construct_from(p: *mut i32, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut i32 = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
