#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut alive_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copies_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(CppRecord, DefaultConstructible, Swappable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Buffer >>)]
#[constructor(constructor_3, RvalueRef<Buffer >)]
pub struct Buffer {
    pub data: [i32; 4],
    pub size: i32,
}
impl Buffer {
    pub unsafe fn constructor_1(this: *mut Self, mut size: i32) {
        (&raw mut (*this).data).write([0_i32; 4]);
        (&raw mut (*this).size).write(size);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    (*this).data[(i) as usize] = if ((i) < (size)) { i } else { -1_i32 };
                }
                PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
            }
        }
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0))).bind_lvalue(),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Buffer>>) {
        let o = (o.as_ptr() as *const Buffer);
        (&raw mut (*this).data).write([0_i32; 4]);
        (&raw mut (*this).size).write((*o).size);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    (*this).data[(i) as usize] = (*o).data[(i) as usize];
                }
                PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
            }
        }
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0))).bind_lvalue(),
        );
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1))).bind_lvalue(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Buffer>) {
        let o = (o.as_ptr() as *mut Buffer);
        (&raw mut (*this).data).write([0_i32; 4]);
        (&raw mut (*this).size).write((*o).size);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    (*this).data[(i) as usize] = (*o).data[(i) as usize];
                    (*o).data[(i) as usize] = -1_i32;
                }
                PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
            }
        }
        (*o).size = 0;
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0))).bind_lvalue(),
        );
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2))).bind_lvalue(),
        );
    }
}
impl Destructible for Buffer {
    unsafe fn destroy(this: *mut Self) {
        PrefixDecrement::prefix_decrement(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0))).bind_lvalue(),
        );
    }
}
impl CopyAssignable for Buffer {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRef<Const<Buffer>>) -> *mut Buffer {
        let o = (o.as_ptr() as *const Buffer);
        if (((this).cast_const()) == (o)) {
            return &mut (*this);
        }
        (*this).size = (*o).size;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    (*this).data[(i) as usize] = (*o).data[(i) as usize];
                }
                PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
            }
        }
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1))).bind_lvalue(),
        );
        return &mut (*this);
    }
}
impl MoveAssignable for Buffer {
    unsafe fn move_assign(this: *mut Self, o: RvalueRef<Buffer>) -> *mut Buffer {
        let o = (o.as_ptr() as *mut Buffer);
        if ((this) == (o)) {
            return &mut (*this);
        }
        (*this).size = (*o).size;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    (*this).data[(i) as usize] = (*o).data[(i) as usize];
                    (*o).data[(i) as usize] = -1_i32;
                }
                PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
            }
        }
        (*o).size = 0;
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2))).bind_lvalue(),
        );
        return &mut (*this);
    }
}
pub unsafe fn make_3(__return: *mut Buffer, mut size: i32) {
    object!(b, Buffer::constructor_1(size));
    Buffer::constructor_3(__return, RvalueRef::bind(&mut b));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(a, Buffer::constructor_1(4));
        object!(b, Buffer::constructor_2(LvalueRef::bind(&a)));
        assert!(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)) == (2))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (1)))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (0))
        );
        b.data[(0) as usize] = 100;
        assert!(((a.data[(0) as usize]) == (0)));
        object!(c, Buffer::constructor_3(RvalueRef::bind(&mut a)));
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)) == (3))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (1))
        );
        assert!(((a.size) == (0)) && ((a.data[(0) as usize]) == (-1_i32)));
        assert!(((c.size) == (4)) && ((c.data[(3) as usize]) == (3)));
        object!(d, Buffer, |d| make_3(d, 2,));
        assert!(
            ((d.size) == (2)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (2))
        );
        assign!(d = b);
        assert!(
            (((d.size) == (4)) && ((d.data[(0) as usize]) == (100)))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (2))
        );
        assign!(d = RvalueRef(c));
        assert!(
            (((d.data[(0) as usize]) == (0)) && ((c.size) == (0)))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (3))
        );
        ({
            let _o: *mut Buffer = &mut d;
            assign!(d = RvalueRef(*_o))
        });
        assert!(
            ((d.size) == (4)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (3))
        );
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const alive_0);
    std::cell::LazyCell::force(&*&raw const copies_1);
    std::cell::LazyCell::force(&*&raw const moves_2);
}
