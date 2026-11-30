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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct Inner {
    pub a: i32,
    pub name: [libc::c_char; 8],
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct Header {
    pub tag: i32,
    pub size: i16,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    CopyAssignableUnsafe,
    Default,
)]
pub struct Outer {
    pub x: i32,
    pub inner: Inner,
    pub items: [Inner; 3],
    pub v: Vec<i32>,
    pub cursor: *mut i32,
    pub buf: [i32; 4],
}
impl Outer {
    pub unsafe fn next(&mut self) -> i32 {
        return self.buf[(self.x.postfix_inc()) as usize];
    }
    pub unsafe fn sum(&self) -> i32 {
        return ((self.x) + (self.inner.a));
    }
    pub unsafe fn push(&mut self, mut k: i32) {
        {
            let __a1 = ((k) + (self.x));
            self.v.push(__a1)
        };
    }
}
impl MoveConstructibleUnsafe for Outer {
    unsafe fn move_constructor(&mut self, _a0: *mut Outer) {
        (&raw mut self.x).write((*_a0).x);
        (&raw mut self.inner).write((*_a0).inner);
        (&raw mut self.items).write(std::array::from_fn::<_, 3, _>(|__i: usize| {
            (*_a0).items[(__i)]
        }));
        (&raw mut self.v).write(std::mem::take(&mut (*_a0).v));
        (&raw mut self.cursor).write((*_a0).cursor);
        (&raw mut self.buf).write(std::array::from_fn::<_, 4, _>(|__i: usize| {
            (*_a0).buf[(__i)]
        }));
    }
}
impl MoveAssignableUnsafe for Outer {
    unsafe fn move_assign(&mut self, _a0: *mut Outer) -> *mut Outer {
        self.x = (*_a0).x;
        self.inner = (*_a0).inner;
        {
            let mut __tmp_0 = { ((&mut self.items as *mut [Inner; 3]) as *mut ::libc::c_void) };
            let mut __tmp_1 = { ((&mut (*_a0).items as *mut [Inner; 3]) as *const ::libc::c_void) };
            if 36_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 36_usize)
            }
            __tmp_0
        };
        {
            self.v = std::mem::take(&mut (*_a0).v);
        };
        self.cursor = (*_a0).cursor;
        {
            let mut __tmp_2 = { ((&mut self.buf as *mut [i32; 4]) as *mut ::libc::c_void) };
            let mut __tmp_3 = { ((&mut (*_a0).buf as *mut [i32; 4]) as *const ::libc::c_void) };
            if 16_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 16_usize)
            }
            __tmp_2
        };
        return &mut (*(self as *mut Outer));
    }
}
pub unsafe fn set_0(mut p: *mut i32, mut value: i32) {
    (*p) = value;
}
pub unsafe fn bump_1(mut o: *mut Outer) -> i32 {
    (*o).x.postfix_inc();
    return 1;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut o: Outer = <Outer>::default();
    o.x = 1;
    let mut px: *mut i32 = (&mut o.x as *mut i32);
    (*px) = 2;
    assert!(((o.x) == (2)));
    let mut pa: *mut i32 = (&mut o.inner.a as *mut i32);
    (unsafe { set_0(pa, 3) });
    assert!(((o.inner.a) == (3)));
    let mut pi: *mut i32 = (&mut o.items[(1) as usize].a as *mut i32);
    (*pi) = 4;
    assert!(((o.items[(1) as usize].a) == (4)));
    assert!(((&mut o.items[(0) as usize].a as *mut i32) != (pi)));
    let mut name: *mut libc::c_char = o.inner.name.as_mut_ptr();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                (*name.offset((i) as isize)) =
                    (((('a' as libc::c_char) as i32) + (i)) as libc::c_char);
            }
            i.prefix_inc();
        }
    }
    assert!(((libc::strlen((o.inner.name.as_mut_ptr()).cast_const())) == (3_usize)));
    assert!(
        ((name.offset((3) as isize)) == (&mut o.inner.name[(3) as usize] as *mut libc::c_char))
    );
    o.cursor = (&mut o.buf[(1) as usize] as *mut i32);
    (*o.cursor) = 5;
    (*o.cursor.postfix_inc()) += 1;
    assert!(
        ((o.buf[(1) as usize]) == (6)) && ((o.cursor) == (&mut o.buf[(2) as usize] as *mut i32))
    );
    o.x = 0;
    let mut first: i32 = (unsafe { Outer::next(&mut o) });
    assert!(((first) == (0)) && ((o.x) == (1)));
    o.x = ((o.inner.a) + (unsafe { bump_1((&mut o as *mut Outer)) }));
    assert!(((o.x) == (4)));
    (unsafe {
        let _k: i32 = o.inner.a;
        Outer::push(&mut o, _k)
    });
    assert!(((o.v.len()) == (1_usize)) && ((o.v[(0_usize)]) == (7)));
    assert!(((unsafe { Outer::sum(&o,) }) == (7)));
    let mut y: i32 = 0;
    {
        let mut __tmp_4 = { ((&mut o.items[(2) as usize].a as *mut i32) as *mut ::libc::c_void) };
        let mut __tmp_5 = { ((&mut o.items[(1) as usize].a as *mut i32) as *const ::libc::c_void) };
        if ::std::mem::size_of::<i32>() != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, ::std::mem::size_of::<i32>())
        }
        __tmp_4
    };
    {
        let mut __tmp_6 = { ((&mut y as *mut i32) as *mut ::libc::c_void) };
        let mut __tmp_7 = { ((&mut o.items[(2) as usize].a as *mut i32) as *const ::libc::c_void) };
        if ::std::mem::size_of::<i32>() != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, ::std::mem::size_of::<i32>())
        }
        __tmp_6
    };
    assert!(((y) == (4)));
    let mut bytes: [u8; 8] = [0_u8; 8];
    let mut view: *mut Header = (bytes.as_mut_ptr() as *mut Header);
    (*view).tag = 16909060;
    assert!(((bytes[(0) as usize] as i32) == (4)) || ((bytes[(3) as usize] as i32) == (4)));
    (unsafe { set_0((&mut (*view).tag as *mut i32), 0) });
    assert!(((bytes[(0) as usize] as i32) == (0)) && ((bytes[(3) as usize] as i32) == (0)));
    (*view).size = 1_i16;
    assert!((((bytes[(4) as usize] as i32) + (bytes[(5) as usize] as i32)) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
