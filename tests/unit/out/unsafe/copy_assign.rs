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
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct Partial {
    pub v: i32,
    pub keep: i32,
}
impl Partial {
    pub unsafe fn construct(&mut self, mut v: i32, mut keep: i32) {
        (&raw mut self.v).write(v);
        (&raw mut self.keep).write(keep);
    }
}
impl CopyConstructibleUnsafe for Partial {
    unsafe fn copy_constructor(&mut self, o: *const Partial) {
        (&raw mut self.v).write((*o).v);
        (&raw mut self.keep).write((*o).keep);
    }
}
impl CopyAssignableUnsafe for Partial {
    unsafe fn copy_assign(&mut self, o: *const Partial) -> *mut Partial {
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
            let mut __v: Partial = <Partial>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Partial);
            __v
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct NonConstAssign {
    pub mark: i32,
}
impl NonConstAssign {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.mark).write(0);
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
                let mut __v: NonConstAssign = <NonConstAssign>::zero_init();
                NonConstAssign::construct(&mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct RefQualified {
    pub mark: i32,
}
impl RefQualified {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.mark).write(0);
    }
}
impl CopyAssignableUnsafe for RefQualified {
    unsafe fn copy_assign(&mut self, o: *const RefQualified) -> *mut RefQualified {
        self.mark = (((*o).mark) + (1));
        return &mut (*(self as *mut RefQualified));
    }
}
impl Default for RefQualified {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RefQualified = <RefQualified>::zero_init();
                RefQualified::construct(&mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct Holder {
    pub p: Partial,
    pub arr: [Partial; 2],
}
impl CopyAssignableUnsafe for Holder {
    unsafe fn copy_assign(&mut self, _a0: *const Holder) -> *mut Holder {
        (unsafe {
            let _o: *const Partial = &(*_a0).p;
            CopyAssignableUnsafe::copy_assign(&mut self.p, _o)
        });
        {
            let mut __i0: usize = 0_usize;
            'loop_: while ((__i0) != (2_usize)) {
                'for_body: {
                    (unsafe {
                        let _o: *const Partial = &(*_a0).arr[(__i0)];
                        CopyAssignableUnsafe::copy_assign(&mut self.arr[(__i0)], _o)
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
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct CopyCounted {
    pub v: i32,
}
impl CopyCounted {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl CopyConstructibleUnsafe for CopyCounted {
    unsafe fn copy_constructor(&mut self, o: *const CopyCounted) {
        (&raw mut self.v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for CopyCounted {
    unsafe fn copy_assign(&mut self, _a0: *const CopyCounted) -> *mut CopyCounted {
        self.v = (*_a0).v;
        return &mut (*(self as *mut CopyCounted));
    }
}
impl Clone for CopyCounted {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: CopyCounted = <CopyCounted>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const CopyCounted);
            __v
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct HasCopyCounted {
    pub c: CopyCounted,
    pub arr: [CopyCounted; 2],
}
impl CopyAssignableUnsafe for HasCopyCounted {
    unsafe fn copy_assign(&mut self, _a0: *const HasCopyCounted) -> *mut HasCopyCounted {
        (unsafe {
            let _arg0: *const CopyCounted = &(*_a0).c;
            CopyAssignableUnsafe::copy_assign(&mut self.c, _arg0)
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
        let mut __v: Partial = <Partial>::zero_init();
        Partial::construct(&mut __v, { 1 }, { 100 });
        __v
    };
    let mut b: Partial = {
        let mut __v: Partial = <Partial>::zero_init();
        Partial::construct(&mut __v, { 2 }, { 200 });
        __v
    };
    let mut c: Partial = {
        let mut __v: Partial = <Partial>::zero_init();
        Partial::construct(&mut __v, { 3 }, { 300 });
        __v
    };
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut a, &b) });
    assert!(((a.v) == (2)) && ((a.keep) == (100)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (1)));
    (unsafe {
        CopyAssignableUnsafe::copy_assign(
            &mut c,
            &(*(unsafe { CopyAssignableUnsafe::copy_assign(&mut a, &b) })),
        )
    });
    assert!(((c.v) == (2)) && ((c.keep) == (300)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (3)));
    (unsafe {
        let _o: *const Partial = &a;
        CopyAssignableUnsafe::copy_assign(&mut a, _o)
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (3)));
    (unsafe {
        let mut _o: Partial = {
            let mut __v: Partial = <Partial>::zero_init();
            Partial::construct(&mut __v, { 9 }, { 900 });
            __v
        };
        CopyAssignableUnsafe::copy_assign(&mut a, &mut _o)
    });
    assert!(((a.v) == (9)) && ((a.keep) == (100)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (4)));
    let ra: *mut Partial = &mut a;
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut (*ra), &c) });
    assert!(((a.v) == (2)));
    let mut pa: *mut Partial = (&mut a as *mut Partial);
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut (*pa), &b) });
    assert!(((a.v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (6)));
    let mut h: Holder = Holder {
        p: {
            let mut __v: Partial = <Partial>::zero_init();
            Partial::construct(&mut __v, { 4 }, { 40 });
            __v
        },
        arr: [
            {
                let mut __v: Partial = <Partial>::zero_init();
                Partial::construct(&mut __v, { 5 }, { 50 });
                __v
            },
            {
                let mut __v: Partial = <Partial>::zero_init();
                Partial::construct(&mut __v, { 6 }, { 60 });
                __v
            },
        ],
    };
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut h.p, &b) });
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut h.arr[(1) as usize], &c) });
    assert!(((h.p.v) == (2)) && ((h.p.keep) == (40)));
    assert!(((h.arr[(1) as usize].v) == (2)) && ((h.arr[(1) as usize].keep) == (60)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (8)));
    let mut n: NonConstAssign = {
        let mut __v: NonConstAssign = <NonConstAssign>::zero_init();
        NonConstAssign::construct(&mut __v);
        __v
    };
    let mut n1: NonConstAssign = {
        let mut __v: NonConstAssign = <NonConstAssign>::zero_init();
        NonConstAssign::construct(&mut __v);
        __v
    };
    let mut n2: NonConstAssign = {
        let mut __v: NonConstAssign = <NonConstAssign>::zero_init();
        NonConstAssign::construct(&mut __v);
        __v
    };
    let cn: NonConstAssign = {
        let mut __v: NonConstAssign = <NonConstAssign>::zero_init();
        NonConstAssign::construct(&mut __v);
        __v
    };
    (unsafe { NonConstAssign::operator_assign_2(&mut n1, &mut n) });
    (unsafe { NonConstAssign::operator_assign_3(&mut n2, &cn) });
    assert!(((n1.mark) == (1)));
    assert!(((n2.mark) == (10)));
    let mut r: RefQualified = {
        let mut __v: RefQualified = <RefQualified>::zero_init();
        RefQualified::construct(&mut __v);
        __v
    };
    let mut r1: RefQualified = {
        let mut __v: RefQualified = <RefQualified>::zero_init();
        RefQualified::construct(&mut __v);
        __v
    };
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut r1, &r) });
    assert!(((r1.mark) == (1)));
    let mut h2: Holder = Holder {
        p: {
            let mut __v: Partial = <Partial>::zero_init();
            Partial::construct(&mut __v, { 7 }, { 70 });
            __v
        },
        arr: [
            {
                let mut __v: Partial = <Partial>::zero_init();
                Partial::construct(&mut __v, { 8 }, { 80 });
                __v
            },
            {
                let mut __v: Partial = <Partial>::zero_init();
                Partial::construct(&mut __v, { 9 }, { 90 });
                __v
            },
        ],
    };
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut h2, &h) });
    assert!(((h2.p.v) == (2)) && ((h2.p.keep) == (70)));
    assert!(((h2.arr[(1) as usize].v) == (2)) && ((h2.arr[(1) as usize].keep) == (90)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (11)));
    let mut cc1: CopyCounted = {
        let mut __v: CopyCounted = <CopyCounted>::zero_init();
        CopyCounted::construct(&mut __v, { 1 });
        __v
    };
    let mut cc2: CopyCounted = {
        let mut __v: CopyCounted = <CopyCounted>::zero_init();
        CopyCounted::construct(&mut __v, { 2 });
        __v
    };
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut cc1, &cc2) });
    assert!(((cc1.v) == (2)));
    let mut hc1: HasCopyCounted = HasCopyCounted {
        c: {
            let mut __v: CopyCounted = <CopyCounted>::zero_init();
            CopyCounted::construct(&mut __v, { 1 });
            __v
        },
        arr: [
            {
                let mut __v: CopyCounted = <CopyCounted>::zero_init();
                CopyCounted::construct(&mut __v, { 2 });
                __v
            },
            {
                let mut __v: CopyCounted = <CopyCounted>::zero_init();
                CopyCounted::construct(&mut __v, { 3 });
                __v
            },
        ],
    };
    let mut hc2: HasCopyCounted = HasCopyCounted {
        c: {
            let mut __v: CopyCounted = <CopyCounted>::zero_init();
            CopyCounted::construct(&mut __v, { 4 });
            __v
        },
        arr: [
            {
                let mut __v: CopyCounted = <CopyCounted>::zero_init();
                CopyCounted::construct(&mut __v, { 5 });
                __v
            },
            {
                let mut __v: CopyCounted = <CopyCounted>::zero_init();
                CopyCounted::construct(&mut __v, { 6 });
                __v
            },
        ],
    };
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut hc1, &hc2) });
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
