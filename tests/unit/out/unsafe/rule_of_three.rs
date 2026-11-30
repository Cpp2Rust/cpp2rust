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
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct Buffer {
    pub data: [i32; 4],
    pub size: i32,
}
impl Buffer {
    pub unsafe fn construct(&mut self, mut size: i32) {
        (&raw mut self.data).write([0_i32; 4]);
        (&raw mut self.size).write(size);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    self.data[(i) as usize] = if ((i) < (size)) { i } else { -1_i32 };
                }
                i.prefix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)).prefix_inc();
    }
}
impl DestructibleUnsafe for Buffer {
    unsafe fn destroy(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)).prefix_dec();
    }
}
impl CopyConstructibleUnsafe for Buffer {
    unsafe fn copy_constructor(&mut self, o: *const Buffer) {
        (&raw mut self.data).write([0_i32; 4]);
        (&raw mut self.size).write((*o).size);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    self.data[(i) as usize] = (*o).data[(i) as usize];
                }
                i.prefix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for Buffer {
    unsafe fn copy_assign(&mut self, o: *const Buffer) -> *mut Buffer {
        if (((self as *mut Buffer).cast_const()) == (o)) {
            return &mut (*(self as *mut Buffer));
        }
        self.size = (*o).size;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    self.data[(i) as usize] = (*o).data[(i) as usize];
                }
                i.prefix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)).prefix_inc();
        return &mut (*(self as *mut Buffer));
    }
}
impl Clone for Buffer {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Buffer = <Buffer>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Buffer);
            __v
        }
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
        let mut a: Buffer = {
            let mut __v: Buffer = <Buffer>::zero_init();
            Buffer::construct(&mut __v, { 4 });
            __v
        };
        let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
        let mut b: Buffer = {
            let mut __v: Buffer = <Buffer>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, { &a });
            __v
        };
        let _dtor_b = std::mem::DropGuard::new(&raw mut b, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)) == (2))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (1))
        );
        b.data[(0) as usize] = 100;
        assert!(((a.data[(0) as usize]) == (0)));
        let mut c: Buffer = {
            let mut __v: Buffer = <Buffer>::zero_init();
            Buffer::construct(&mut __v, { 2 });
            __v
        };
        let _dtor_c = std::mem::DropGuard::new(&raw mut c, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
        (unsafe { CopyAssignableUnsafe::copy_assign(&mut c, &a) });
        assert!(((c.size) == (4)) && ((c.data[(3) as usize]) == (3)));
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)) == (3))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (2))
        );
        (unsafe {
            let _o: *const Buffer = &c;
            CopyAssignableUnsafe::copy_assign(&mut c, _o)
        });
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (2)));
        assert!(((unsafe { sum_2(&a,) }) == (6)));
        assert!(((unsafe { sum_2(&b,) }) == (106)));
        let mut d: Buffer = {
            let mut __v: Buffer = <Buffer>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, { &a });
            __v
        };
        let _dtor_d = std::mem::DropGuard::new(&raw mut d, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)) == (4))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (3))
        );
        assert!(((a.size) == (4)) && ((a.data[(3) as usize]) == (3)));
        (unsafe { CopyAssignableUnsafe::copy_assign(&mut d, &b) });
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
