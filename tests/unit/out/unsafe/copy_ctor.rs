extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
pub struct Counted {
    pub v: i32,
}
impl Counted {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl CopyConstructibleUnsafe for Counted {
    unsafe fn copy_constructor(&mut self, o: *const Counted) {
        (&raw mut self.v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for Counted {
    unsafe fn copy_assign(&mut self, _a0: *const Counted) -> *mut Counted {
        self.v = (*_a0).v;
        return &mut (*(self as *mut Counted));
    }
}
impl Clone for Counted {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Counted = <Counted>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Counted);
            __v
        }
    }
}
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct NonConst {
    pub mark: i32,
}
impl NonConst {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.mark).write(0);
    }
    pub unsafe fn construct_1(&mut self, o: *mut NonConst) {
        (&raw mut self.mark).write((((*o).mark) + (1)));
    }
    pub unsafe fn construct_2(&mut self, o: *const NonConst) {
        (&raw mut self.mark).write((((*o).mark) + (10)));
    }
}
impl CopyAssignableUnsafe for NonConst {
    unsafe fn copy_assign(&mut self, _a0: *const NonConst) -> *mut NonConst {
        self.mark = (*_a0).mark;
        return &mut (*(self as *mut NonConst));
    }
}
impl Clone for NonConst {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: NonConst = <NonConst>::zero_init();
            NonConst::construct_1(&mut __v, self as *const NonConst as *mut NonConst);
            __v
        }
    }
}
impl Default for NonConst {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NonConst = <NonConst>::zero_init();
                NonConst::construct(&mut __v);
                __v
            }
        }
    }
}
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
pub struct Ignored {
    pub v: i32,
}
impl Ignored {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl CopyConstructibleUnsafe for Ignored {
    unsafe fn copy_constructor(&mut self, _a0: *const Ignored) {
        (&raw mut self.v).write(-1_i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for Ignored {
    unsafe fn copy_assign(&mut self, _a0: *const Ignored) -> *mut Ignored {
        self.v = (*_a0).v;
        return &mut (*(self as *mut Ignored));
    }
}
impl Clone for Ignored {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Ignored = <Ignored>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Ignored);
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
pub struct Holder {
    pub c: Counted,
    pub arr: [Counted; 2],
}
impl CopyAssignableUnsafe for Holder {
    unsafe fn copy_assign(&mut self, _a0: *const Holder) -> *mut Holder {
        (unsafe {
            let _arg0: *const Counted = &(*_a0).c;
            CopyAssignableUnsafe::copy_assign(&mut self.c, _arg0)
        });
        {
            let mut __tmp_0 = { ((&mut self.arr as *mut [Counted; 2]) as *mut ::libc::c_void) };
            let mut __tmp_1 = { ((&(*_a0).arr as *const [Counted; 2]) as *const ::libc::c_void) };
            if 8_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 8_usize)
            }
            __tmp_0
        };
        return &mut (*(self as *mut Holder));
    }
}
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct Box_int_ {
    pub val: i32,
}
impl Box_int_ {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.val).write(v);
    }
}
impl CopyConstructibleUnsafe for Box_int_ {
    unsafe fn copy_constructor(&mut self, o: *const Box_int_) {
        (&raw mut self.val).write((*o).val);
    }
}
impl MoveConstructibleUnsafe for Box_int_ {
    unsafe fn move_constructor(&mut self, _a0: *mut Box_int_) {
        (&raw mut self.val).write((*_a0).val);
    }
}
impl Clone for Box_int_ {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Box_int_ = <Box_int_>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Box_int_);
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
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct Owner {
    pub box_: Box_int_,
}
impl MoveConstructibleUnsafe for Owner {
    unsafe fn move_constructor(&mut self, _a0: *mut Owner) {
        (&raw mut self.box_).write({
            let mut __v: Box_int_ = <Box_int_>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*_a0).box_ });
            __v
        });
    }
}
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
pub struct OutOfLine {
    pub v: i32,
}
impl OutOfLine {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl CopyConstructibleUnsafe for OutOfLine {
    unsafe fn copy_constructor(&mut self, o: *const OutOfLine) {
        (&raw mut self.v).write((((*o).v) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for OutOfLine {
    unsafe fn copy_assign(&mut self, _a0: *const OutOfLine) -> *mut OutOfLine {
        self.v = (*_a0).v;
        return &mut (*(self as *mut OutOfLine));
    }
}
impl Clone for OutOfLine {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: OutOfLine = <OutOfLine>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const OutOfLine);
            __v
        }
    }
}
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct Tracked {
    pub copied_from: i32,
}
impl CopyConstructibleUnsafe for Tracked {
    unsafe fn copy_constructor(&mut self, o: *const Tracked) {
        (&raw mut self.copied_from).write(0);
        (*(&raw const (*o).copied_from).cast_mut()).prefix_inc();
    }
}
impl CopyAssignableUnsafe for Tracked {
    unsafe fn copy_assign(&mut self, o: *const Tracked) -> *mut Tracked {
        (*(&raw const (*o).copied_from).cast_mut()).prefix_inc();
        return &mut (*(self as *mut Tracked));
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Tracked = <Tracked>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Tracked);
            __v
        }
    }
}
impl Default for Tracked {
    fn default() -> Self {
        unsafe { Tracked { copied_from: 0 } }
    }
}
pub unsafe fn touch_1(mut t: *const Tracked) {
    (*(&raw const (*t).copied_from).cast_mut()).prefix_inc();
}
pub unsafe fn by_value_2(mut c: Counted) -> i32 {
    return c.v;
}
pub unsafe fn make_3(mut v: i32) -> Counted {
    let mut c: Counted = {
        let mut __v: Counted = <Counted>::zero_init();
        Counted::construct(&mut __v, { v });
        __v
    };
    return {
        let mut __v: Counted = <Counted>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &c });
        __v
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Counted = {
        let mut __v: Counted = <Counted>::zero_init();
        Counted::construct(&mut __v, { 1 });
        __v
    };
    let mut b: Counted = {
        let mut __v: Counted = <Counted>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &a });
        __v
    };
    let mut c: Counted = {
        let mut __v: Counted = <Counted>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &a });
        __v
    };
    let mut d: Counted = {
        let mut __v: Counted = <Counted>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &a });
        __v
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (3)));
    assert!((((b.v) == (1)) && ((c.v) == (1))) && ((d.v) == (1)));
    assert!(
        ((unsafe {
            by_value_2({
                let mut __v: Counted = <Counted>::zero_init();
                CopyConstructibleUnsafe::copy_constructor(&mut __v, { &a });
                __v
            })
        }) == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (4)));
    let mut e: Counted = (unsafe { make_3(5) });
    assert!(((e.v) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    let mut f: Counted = {
        let mut __v: Counted = <Counted>::zero_init();
        Counted::construct(&mut __v, { 6 });
        __v
    };
    assert!(((f.v) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    let g: Counted = {
        let mut __v: Counted = <Counted>::zero_init();
        Counted::construct(&mut __v, { 7 });
        __v
    };
    let mut h: Counted = {
        let mut __v: Counted = <Counted>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &g });
        __v
    };
    assert!(((h.v) == (7)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (6)));
    let mut hold: Holder = Holder {
        c: {
            let mut __v: Counted = <Counted>::zero_init();
            Counted::construct(&mut __v, { 8 });
            __v
        },
        arr: [
            {
                let mut __v: Counted = <Counted>::zero_init();
                Counted::construct(&mut __v, { 9 });
                __v
            },
            {
                let mut __v: Counted = <Counted>::zero_init();
                Counted::construct(&mut __v, { 10 });
                __v
            },
        ],
    };
    let mut hold2: Holder = hold.clone();
    assert!(
        (((hold2.c.v) == (8)) && ((hold2.arr[(0) as usize].v) == (9)))
            && ((hold2.arr[(1) as usize].v) == (10))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (9)));
    let mut vec_: Vec<Counted> = Vec::new();
    {
        let a0_clone = a.clone();
        vec_.push(a0_clone)
    };
    assert!(((vec_[(0_usize)].v) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (10)));
    let mut i1: Ignored = {
        let mut __v: Ignored = <Ignored>::zero_init();
        Ignored::construct(&mut __v, { 1 });
        __v
    };
    let mut i2: Ignored = {
        let mut __v: Ignored = <Ignored>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &i1 });
        __v
    };
    assert!(((i1.v) == (1)) && ((i2.v) == (-1_i32)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (11)));
    let mut o: Owner = Owner {
        box_: {
            let mut __v: Box_int_ = <Box_int_>::zero_init();
            Box_int_::construct(&mut __v, { 3 });
            __v
        },
    };
    let mut o2: Owner = {
        let mut __v: Owner = <Owner>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut o });
        __v
    };
    assert!(((o2.box_.val) == (3)));
    let mut ol1: OutOfLine = {
        let mut __v: OutOfLine = <OutOfLine>::zero_init();
        OutOfLine::construct(&mut __v, { 5 });
        __v
    };
    let mut ol2: OutOfLine = {
        let mut __v: OutOfLine = <OutOfLine>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &ol1 });
        __v
    };
    assert!(((ol2.v) == (105)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (12)));
    let mut n: NonConst = {
        let mut __v: NonConst = <NonConst>::zero_init();
        NonConst::construct(&mut __v);
        __v
    };
    let mut n1: NonConst = {
        let mut __v: NonConst = <NonConst>::zero_init();
        NonConst::construct_1(&mut __v, { &mut n });
        __v
    };
    let cn: NonConst = {
        let mut __v: NonConst = <NonConst>::zero_init();
        NonConst::construct(&mut __v);
        __v
    };
    let mut n2: NonConst = {
        let mut __v: NonConst = <NonConst>::zero_init();
        NonConst::construct_2(&mut __v, { &cn });
        __v
    };
    assert!(((n1.mark) == (1)));
    assert!(((n2.mark) == (10)));
    let mut t1: Tracked = <Tracked>::default();
    let mut t2: Tracked = {
        let mut __v: Tracked = <Tracked>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &t1 });
        __v
    };
    (unsafe { CopyAssignableUnsafe::copy_assign(&mut t2, &t1) });
    assert!(((t1.copied_from) == (2)));
    let ct: Tracked = <Tracked>::default();
    let mut t3: Tracked = {
        let mut __v: Tracked = <Tracked>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &ct });
        __v
    };
    (unsafe { touch_1((&ct as *const Tracked)) });
    assert!(((ct.copied_from) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
}
