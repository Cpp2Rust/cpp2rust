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
#[derive(VaArg, FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct Elem {
    pub v: i32,
}
impl Elem {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(Elem { v: v });
    }
    pub unsafe fn copy_from(&mut self, other: *const Elem) {
        (self as *mut Self).write(Elem {
            v: (((*other).v) + (100)),
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn move_from(&mut self, other: *mut Elem) {
        (self as *mut Self).write(Elem {
            v: (((*other).v) + (1000)),
        });
        (*other).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
impl Clone for Elem {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<Elem>::uninit();
            Elem::copy_from(&mut *__v.as_mut_ptr(), self as *const Elem);
            __v.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, MoveCtorUnsafe, Default)]
pub struct Two {
    pub a: Elem,
    pub b: Elem,
}
impl Two {
    pub unsafe fn move_from(&mut self, _a0: *mut Two) {
        (self as *mut Self).write(Two {
            a: {
                let mut __v = ::std::mem::MaybeUninit::<Elem>::uninit();
                Elem::move_from(&mut *__v.as_mut_ptr(), { &mut (*_a0).a });
                __v.assume_init()
            },
            b: {
                let mut __v = ::std::mem::MaybeUninit::<Elem>::uninit();
                Elem::move_from(&mut *__v.as_mut_ptr(), { &mut (*_a0).b });
                __v.assume_init()
            },
        });
    }
}
pub unsafe fn make_two_2() -> Two {
    return Two {
        a: {
            let mut __v = ::std::mem::MaybeUninit::<Elem>::uninit();
            Elem::new(&mut *__v.as_mut_ptr(), { 1 });
            __v.assume_init()
        },
        b: {
            let mut __v = ::std::mem::MaybeUninit::<Elem>::uninit();
            Elem::new(&mut *__v.as_mut_ptr(), { 2 });
            __v.assume_init()
        },
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t: Two = Two {
        a: {
            let mut __v = ::std::mem::MaybeUninit::<Elem>::uninit();
            Elem::new(&mut *__v.as_mut_ptr(), { 1 });
            __v.assume_init()
        },
        b: {
            let mut __v = ::std::mem::MaybeUninit::<Elem>::uninit();
            Elem::new(&mut *__v.as_mut_ptr(), { 2 });
            __v.assume_init()
        },
    };
    let mut base_copies: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    let mut base_moves: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1));
    let mut __decomp_3: Two = t.clone();
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((base_copies) + (2))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (base_moves)));
    assert!(((__decomp_3.a.v) == (101)));
    assert!(((__decomp_3.b.v) == (102)));
    let __decomp_4: *mut Two = &mut t;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((base_copies) + (2))));
    assert!((((*__decomp_4).a.v) == (1)));
    (*__decomp_4).a.v = 50;
    assert!(((t.a.v) == (50)));
    let mut __decomp_5: Two = {
        let mut __v = ::std::mem::MaybeUninit::<Two>::uninit();
        Two::move_from(&mut *__v.as_mut_ptr(), { &mut t });
        __v.assume_init()
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == ((base_moves) + (2))));
    assert!(((__decomp_5.a.v) == (1050)));
    assert!(((__decomp_5.b.v) == (1002)));
    assert!(((t.a.v) == (-1_i32)));
    let mut before_copies: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    let mut before_moves: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1));
    let mut __decomp_6: Two = (unsafe { make_two_2() });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (before_copies)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (before_moves)));
    assert!(((__decomp_6.a.v) == (1)));
    let mut p: (Elem, Elem) = (
        {
            let mut __v = ::std::mem::MaybeUninit::<Elem>::uninit();
            Elem::new(&mut *__v.as_mut_ptr(), { 7 });
            __v.assume_init()
        },
        {
            let mut __v = ::std::mem::MaybeUninit::<Elem>::uninit();
            Elem::new(&mut *__v.as_mut_ptr(), { 8 });
            __v.assume_init()
        },
    );
    before_copies = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    let mut __decomp_7: (Elem, Elem) = p.clone();
    let x: *mut Elem = &mut *__decomp_7.get_mut::<0>();
    let y: *mut Elem = &mut *__decomp_7.get_mut::<1>();
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before_copies) + (2)))
    );
    assert!((((*x).v) == ((p.0.v) + (100))));
    assert!((((*y).v) == ((p.1.v) + (100))));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}
