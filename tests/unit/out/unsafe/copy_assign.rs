extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut assigns_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(VaArg, FnPtrArg, CopyAssignUnsafe, Default)]
pub struct Partial {
    pub v: i32,
    pub keep: i32,
}
impl Partial {
    pub unsafe fn new(&mut self, mut v: i32, mut keep: i32) {
        (self as *mut Self).write(Partial { v: v, keep: keep });
    }
    pub unsafe fn copy_from(&mut self, o: *const Partial) {
        (self as *mut Self).write(Partial {
            v: (*o).v,
            keep: (*o).keep,
        });
    }
    pub unsafe fn copy_assign(&mut self, o: *const Partial) -> *mut Partial {
        if (((self as *mut Partial).cast_const()) == (o)) {
            return &mut (*(self as *mut Partial));
        }
        self.v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)).prefix_inc();
        return &mut (*(self as *mut Partial));
    }
}
impl Clone for Partial {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<Partial>::uninit();
            Partial::copy_from(&mut *__v.as_mut_ptr(), self as *const Partial);
            __v.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg)]
pub struct NonConstAssign {
    pub mark: i32,
}
impl NonConstAssign {
    pub unsafe fn new(&mut self) {
        (self as *mut Self).write(NonConstAssign { mark: 0 });
    }
    pub unsafe fn operator_assign_2(&mut self, o: *mut NonConstAssign) -> *mut NonConstAssign {
        self.mark = (((*o).mark) + (1));
        return &mut (*(self as *mut NonConstAssign));
    }
    pub unsafe fn operator_assign_3(&mut self, o: *const NonConstAssign) -> *mut NonConstAssign {
        self.mark = (((*o).mark) + (10));
        return &mut (*(self as *mut NonConstAssign));
    }
}
impl Default for NonConstAssign {
    fn default() -> Self {
        unsafe {
            {
                let mut __v = ::std::mem::MaybeUninit::<NonConstAssign>::uninit();
                NonConstAssign::new(&mut *__v.as_mut_ptr());
                __v.assume_init()
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, CopyAssignUnsafe)]
pub struct RefQualified {
    pub mark: i32,
}
impl RefQualified {
    pub unsafe fn new(&mut self) {
        (self as *mut Self).write(RefQualified { mark: 0 });
    }
    pub unsafe fn copy_assign(&mut self, o: *const RefQualified) -> *mut RefQualified {
        self.mark = (((*o).mark) + (1));
        return &mut (*(self as *mut RefQualified));
    }
}
impl Default for RefQualified {
    fn default() -> Self {
        unsafe {
            {
                let mut __v = ::std::mem::MaybeUninit::<RefQualified>::uninit();
                RefQualified::new(&mut *__v.as_mut_ptr());
                __v.assume_init()
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, CopyAssignUnsafe, Default)]
pub struct Holder {
    pub p: Partial,
    pub arr: [Partial; 2],
}
impl Holder {
    pub unsafe fn copy_assign(&mut self, _a0: *const Holder) -> *mut Holder {
        (unsafe {
            let _o: *const Partial = &(*_a0).p;
            Partial::copy_assign(&mut self.p, _o)
        });
        {
            let mut __i0: usize = 0_usize;
            'loop_: while ((__i0) != (2_usize)) {
                'for_body: {
                    (unsafe {
                        let _o: *const Partial = &(*_a0).arr[(__i0)];
                        Partial::copy_assign(&mut self.arr[(__i0)], _o)
                    });
                }
                __i0.prefix_inc();
            }
        }
        return &mut (*(self as *mut Holder));
    }
}
pub static mut copies_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(VaArg, FnPtrArg, CppFromUnsafe, CopyAssignUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct CopyCounted {
    pub v: i32,
}
impl CopyCounted {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(CopyCounted { v: v });
    }
    pub unsafe fn copy_from(&mut self, o: *const CopyCounted) {
        (self as *mut Self).write(CopyCounted { v: (*o).v });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)).prefix_inc();
    }
    pub unsafe fn copy_assign(&mut self, _a0: *const CopyCounted) -> *mut CopyCounted {
        self.v = (*_a0).v;
        return &mut (*(self as *mut CopyCounted));
    }
}
impl Clone for CopyCounted {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<CopyCounted>::uninit();
            CopyCounted::copy_from(&mut *__v.as_mut_ptr(), self as *const CopyCounted);
            __v.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, CopyAssignUnsafe, Default)]
pub struct HasCopyCounted {
    pub c: CopyCounted,
    pub arr: [CopyCounted; 2],
}
impl HasCopyCounted {
    pub unsafe fn copy_assign(&mut self, _a0: *const HasCopyCounted) -> *mut HasCopyCounted {
        (unsafe {
            let _arg0: *const CopyCounted = &(*_a0).c;
            CopyCounted::copy_assign(&mut self.c, _arg0)
        });
        {
            let mut __tmp_0 = { ((&mut self.arr as *mut [CopyCounted; 2]) as *mut ::libc::c_void) };
            let mut __tmp_1 =
                { ((&(*_a0).arr as *const [CopyCounted; 2]) as *const ::libc::c_void) };
            if 8_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 8_usize)
            }
            __tmp_0
        };
        return &mut (*(self as *mut HasCopyCounted));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Partial = {
        let mut __v = ::std::mem::MaybeUninit::<Partial>::uninit();
        Partial::new(&mut *__v.as_mut_ptr(), { 1 }, { 100 });
        __v.assume_init()
    };
    let mut b: Partial = {
        let mut __v = ::std::mem::MaybeUninit::<Partial>::uninit();
        Partial::new(&mut *__v.as_mut_ptr(), { 2 }, { 200 });
        __v.assume_init()
    };
    let mut c: Partial = {
        let mut __v = ::std::mem::MaybeUninit::<Partial>::uninit();
        Partial::new(&mut *__v.as_mut_ptr(), { 3 }, { 300 });
        __v.assume_init()
    };
    (unsafe { Partial::copy_assign(&mut a, &b) });
    assert!(((a.v) == (2)) && ((a.keep) == (100)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (1)));
    (unsafe { Partial::copy_assign(&mut c, &(*(unsafe { Partial::copy_assign(&mut a, &b) }))) });
    assert!(((c.v) == (2)) && ((c.keep) == (300)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (3)));
    (unsafe {
        let _o: *const Partial = &a;
        Partial::copy_assign(&mut a, _o)
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (3)));
    (unsafe {
        let mut _o: Partial = {
            let mut __v = ::std::mem::MaybeUninit::<Partial>::uninit();
            Partial::new(&mut *__v.as_mut_ptr(), { 9 }, { 900 });
            __v.assume_init()
        };
        Partial::copy_assign(&mut a, &mut _o)
    });
    assert!(((a.v) == (9)) && ((a.keep) == (100)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (4)));
    let ra: *mut Partial = &mut a;
    (unsafe {
        let _o: *const Partial = &c;
        Partial::copy_assign(&mut (*ra), _o)
    });
    assert!(((a.v) == (2)));
    let mut pa: *mut Partial = (&mut a as *mut Partial);
    (unsafe {
        let _o: *const Partial = &b;
        Partial::copy_assign(&mut (*pa), _o)
    });
    assert!(((a.v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (6)));
    let mut h: Holder = Holder {
        p: {
            let mut __v = ::std::mem::MaybeUninit::<Partial>::uninit();
            Partial::new(&mut *__v.as_mut_ptr(), { 4 }, { 40 });
            __v.assume_init()
        },
        arr: [
            {
                let mut __v = ::std::mem::MaybeUninit::<Partial>::uninit();
                Partial::new(&mut *__v.as_mut_ptr(), { 5 }, { 50 });
                __v.assume_init()
            },
            {
                let mut __v = ::std::mem::MaybeUninit::<Partial>::uninit();
                Partial::new(&mut *__v.as_mut_ptr(), { 6 }, { 60 });
                __v.assume_init()
            },
        ],
    };
    (unsafe { Partial::copy_assign(&mut h.p, &b) });
    (unsafe { Partial::copy_assign(&mut h.arr[(1) as usize], &c) });
    assert!(((h.p.v) == (2)) && ((h.p.keep) == (40)));
    assert!(((h.arr[(1) as usize].v) == (2)) && ((h.arr[(1) as usize].keep) == (60)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (8)));
    let mut n: NonConstAssign = {
        let mut __v = ::std::mem::MaybeUninit::<NonConstAssign>::uninit();
        NonConstAssign::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    let mut n1: NonConstAssign = {
        let mut __v = ::std::mem::MaybeUninit::<NonConstAssign>::uninit();
        NonConstAssign::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    let mut n2: NonConstAssign = {
        let mut __v = ::std::mem::MaybeUninit::<NonConstAssign>::uninit();
        NonConstAssign::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    let cn: NonConstAssign = {
        let mut __v = ::std::mem::MaybeUninit::<NonConstAssign>::uninit();
        NonConstAssign::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    (unsafe { NonConstAssign::operator_assign_2(&mut n1, &mut n) });
    (unsafe { NonConstAssign::operator_assign_3(&mut n2, &cn) });
    assert!(((n1.mark) == (1)));
    assert!(((n2.mark) == (10)));
    let mut r: RefQualified = {
        let mut __v = ::std::mem::MaybeUninit::<RefQualified>::uninit();
        RefQualified::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    let mut r1: RefQualified = {
        let mut __v = ::std::mem::MaybeUninit::<RefQualified>::uninit();
        RefQualified::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    (unsafe { RefQualified::copy_assign(&mut r1, &r) });
    assert!(((r1.mark) == (1)));
    let mut h2: Holder = Holder {
        p: {
            let mut __v = ::std::mem::MaybeUninit::<Partial>::uninit();
            Partial::new(&mut *__v.as_mut_ptr(), { 7 }, { 70 });
            __v.assume_init()
        },
        arr: [
            {
                let mut __v = ::std::mem::MaybeUninit::<Partial>::uninit();
                Partial::new(&mut *__v.as_mut_ptr(), { 8 }, { 80 });
                __v.assume_init()
            },
            {
                let mut __v = ::std::mem::MaybeUninit::<Partial>::uninit();
                Partial::new(&mut *__v.as_mut_ptr(), { 9 }, { 90 });
                __v.assume_init()
            },
        ],
    };
    (unsafe { Holder::copy_assign(&mut h2, &h) });
    assert!(((h2.p.v) == (2)) && ((h2.p.keep) == (70)));
    assert!(((h2.arr[(1) as usize].v) == (2)) && ((h2.arr[(1) as usize].keep) == (90)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (11)));
    let mut cc1: CopyCounted = {
        let mut __v = ::std::mem::MaybeUninit::<CopyCounted>::uninit();
        CopyCounted::new(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    };
    let mut cc2: CopyCounted = {
        let mut __v = ::std::mem::MaybeUninit::<CopyCounted>::uninit();
        CopyCounted::new(&mut *__v.as_mut_ptr(), { 2 });
        __v.assume_init()
    };
    (unsafe { CopyCounted::copy_assign(&mut cc1, &cc2) });
    assert!(((cc1.v) == (2)));
    let mut hc1: HasCopyCounted = HasCopyCounted {
        c: {
            let mut __v = ::std::mem::MaybeUninit::<CopyCounted>::uninit();
            CopyCounted::new(&mut *__v.as_mut_ptr(), { 1 });
            __v.assume_init()
        },
        arr: [
            {
                let mut __v = ::std::mem::MaybeUninit::<CopyCounted>::uninit();
                CopyCounted::new(&mut *__v.as_mut_ptr(), { 2 });
                __v.assume_init()
            },
            {
                let mut __v = ::std::mem::MaybeUninit::<CopyCounted>::uninit();
                CopyCounted::new(&mut *__v.as_mut_ptr(), { 3 });
                __v.assume_init()
            },
        ],
    };
    let mut hc2: HasCopyCounted = HasCopyCounted {
        c: {
            let mut __v = ::std::mem::MaybeUninit::<CopyCounted>::uninit();
            CopyCounted::new(&mut *__v.as_mut_ptr(), { 4 });
            __v.assume_init()
        },
        arr: [
            {
                let mut __v = ::std::mem::MaybeUninit::<CopyCounted>::uninit();
                CopyCounted::new(&mut *__v.as_mut_ptr(), { 5 });
                __v.assume_init()
            },
            {
                let mut __v = ::std::mem::MaybeUninit::<CopyCounted>::uninit();
                CopyCounted::new(&mut *__v.as_mut_ptr(), { 6 });
                __v.assume_init()
            },
        ],
    };
    (unsafe { HasCopyCounted::copy_assign(&mut hc1, &hc2) });
    assert!(
        (((hc1.c.v) == (4)) && ((hc1.arr[(0) as usize].v) == (5)))
            && ((hc1.arr[(1) as usize].v) == (6))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const assigns_0);
    std::cell::LazyCell::force(&*&raw const copies_1);
}
