extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut alive_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copies_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct Buffer {
    pub data: [i32; 4],
    pub size: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Buffer {
    unsafe fn constructor(this: *mut Self, (mut size,): (i32,)) {
        (&raw mut (*this).data).write([0_i32; 4]);
        (&raw mut (*this).size).write(size);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    (*this).data[(i) as usize] = if ((i) < (size)) { i } else { -1_i32 };
                }
                i.prefix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)).prefix_inc();
    }
}
impl ConvertibleToUnsafe<Buffer> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Buffer {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Buffer as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Buffer> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Buffer {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Buffer as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Buffer> for RvalueRefUnsafe<i32> {}
impl DestructibleUnsafe for Buffer {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)).prefix_dec();
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Buffer {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<Buffer>>,)) {
        let o = (o.as_ptr() as *const Buffer);
        (&raw mut (*this).data).write([0_i32; 4]);
        (&raw mut (*this).size).write((*o).size);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    (*this).data[(i) as usize] = (*o).data[(i) as usize];
                }
                i.prefix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Buffer {}
impl ConvertibleToUnsafe<Buffer> for LvalueRefUnsafe<Const<Buffer>> {}
impl CopyAssignableUnsafe for Buffer {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRefUnsafe<Const<Buffer>>) -> *mut Buffer {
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
                i.prefix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)).prefix_inc();
        return &mut (*this);
    }
}
pub unsafe fn sum_2(b: *const Buffer) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((*b).size)) {
            'for_body: {
                s += (*b).data[(i) as usize];
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object_unsafe!(a, Buffer, (i32,), (4,));
        object_unsafe!(b, Buffer = <LvalueRefUnsafe<Const<Buffer>>>::bind(&a));
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)) == (2))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (1))
        );
        b.data[(0) as usize] = 100;
        assert!(((a.data[(0) as usize]) == (0)));
        object_unsafe!(c, Buffer, (i32,), (2,));
        assign_unsafe!(c = a);
        assert!(((c.size) == (4)) && ((c.data[(3) as usize]) == (3)));
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)) == (3))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (2))
        );
        (unsafe {
            let _o: *const Buffer = &c;
            assign_unsafe!(c = *_o)
        });
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (2)));
        assert!(((unsafe { sum_2(&a,) }) == (6)));
        assert!(((unsafe { sum_2(&b,) }) == (106)));
        object_unsafe!(d, Buffer = <LvalueRefUnsafe<Const<Buffer>>>::bind(&a));
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)) == (4))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (3))
        );
        assert!(((a.size) == (4)) && ((a.data[(3) as usize]) == (3)));
        assign_unsafe!(d = b);
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (4)));
        assert!(((b.data[(0) as usize]) == (100)) && ((d.data[(0) as usize]) == (100)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const alive_0);
    std::cell::LazyCell::force(&*&raw const copies_1);
}
