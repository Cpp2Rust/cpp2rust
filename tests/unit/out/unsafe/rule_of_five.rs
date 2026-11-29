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
pub static mut moves_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    MoveCtorUnsafe,
    CppFromUnsafe,
    CopyAssignUnsafe,
    MoveAssignUnsafe,
    DestructorUnsafe,
    Default,
)]
#[cpp_from(i32, new, value)]
pub struct Buffer {
    pub data: [i32; 4],
    pub size: i32,
}
impl Buffer {
    pub unsafe fn new(&mut self, mut size: i32) {
        (self as *mut Self).write(Buffer {
            data: [0_i32; 4],
            size: size,
        });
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
    pub unsafe fn destructor(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)).prefix_dec();
    }
    pub unsafe fn copy_from(&mut self, o: *const Buffer) {
        (self as *mut Self).write(Buffer {
            data: [0_i32; 4],
            size: (*o).size,
        });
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
    pub unsafe fn move_from(&mut self, o: *mut Buffer) {
        (self as *mut Self).write(Buffer {
            data: [0_i32; 4],
            size: (*o).size,
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    self.data[(i) as usize] = (*o).data[(i) as usize];
                    (*o).data[(i) as usize] = -1_i32;
                }
                i.prefix_inc();
            }
        }
        (*o).size = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)).prefix_inc();
    }
    pub unsafe fn copy_assign(&mut self, o: *const Buffer) -> *mut Buffer {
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
    pub unsafe fn move_assign(&mut self, o: *mut Buffer) -> *mut Buffer {
        if ((self as *mut Buffer) == (o)) {
            return &mut (*(self as *mut Buffer));
        }
        self.size = (*o).size;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    self.data[(i) as usize] = (*o).data[(i) as usize];
                    (*o).data[(i) as usize] = -1_i32;
                }
                i.prefix_inc();
            }
        }
        (*o).size = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)).prefix_inc();
        return &mut (*(self as *mut Buffer));
    }
}
impl Clone for Buffer {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<Buffer>::uninit();
            Buffer::copy_from(&mut *__v.as_mut_ptr(), self as *const Buffer);
            __v.assume_init()
        }
    }
}
pub unsafe fn make_3(mut size: i32) -> Buffer {
    let mut b: Buffer = {
        let mut __v = ::std::mem::MaybeUninit::<Buffer>::uninit();
        Buffer::new(&mut *__v.as_mut_ptr(), { size });
        __v.assume_init()
    };
    let _dtor_b = std::mem::DropGuard::new(&raw mut b, |__p| unsafe { (*__p).destructor() });
    return {
        let mut __v = ::std::mem::MaybeUninit::<Buffer>::uninit();
        Buffer::move_from(&mut *__v.as_mut_ptr(), { &mut b });
        __v.assume_init()
    };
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
            let mut __v = ::std::mem::MaybeUninit::<Buffer>::uninit();
            Buffer::new(&mut *__v.as_mut_ptr(), { 4 });
            __v.assume_init()
        };
        let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe { (*__p).destructor() });
        let mut b: Buffer = {
            let mut __v = ::std::mem::MaybeUninit::<Buffer>::uninit();
            Buffer::copy_from(&mut *__v.as_mut_ptr(), { &a });
            __v.assume_init()
        };
        let _dtor_b = std::mem::DropGuard::new(&raw mut b, |__p| unsafe { (*__p).destructor() });
        assert!(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)) == (2))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (1)))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (0))
        );
        b.data[(0) as usize] = 100;
        assert!(((a.data[(0) as usize]) == (0)));
        let mut c: Buffer = {
            let mut __v = ::std::mem::MaybeUninit::<Buffer>::uninit();
            Buffer::move_from(&mut *__v.as_mut_ptr(), { &mut a });
            __v.assume_init()
        };
        let _dtor_c = std::mem::DropGuard::new(&raw mut c, |__p| unsafe { (*__p).destructor() });
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_0)) == (3))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (1))
        );
        assert!(((a.size) == (0)) && ((a.data[(0) as usize]) == (-1_i32)));
        assert!(((c.size) == (4)) && ((c.data[(3) as usize]) == (3)));
        let mut d: Buffer = (unsafe { make_3(2) });
        let _dtor_d = std::mem::DropGuard::new(&raw mut d, |__p| unsafe { (*__p).destructor() });
        assert!(
            ((d.size) == (2)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (2))
        );
        (unsafe { Buffer::copy_assign(&mut d, &b) });
        assert!(
            (((d.size) == (4)) && ((d.data[(0) as usize]) == (100)))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (2))
        );
        (unsafe { Buffer::move_assign(&mut d, &mut c) });
        assert!(
            (((d.data[(0) as usize]) == (0)) && ((c.size) == (0)))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (3))
        );
        (unsafe {
            let _o: *mut Buffer = &mut d;
            Buffer::move_assign(&mut d, _o)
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
