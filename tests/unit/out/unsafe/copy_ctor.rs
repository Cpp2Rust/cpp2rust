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
#[derive(VaArg, FnPtrArg, CppFromUnsafe, CopyAssignUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct Counted {
    pub v: i32,
}
impl Counted {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(Counted { v: v });
    }
    pub unsafe fn copy_from(&mut self, o: *const Counted) {
        (self as *mut Self).write(Counted { v: (*o).v });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn copy_assign(&mut self, _a0: *const Counted) -> *mut Counted {
        self.v = (*_a0).v;
        return &mut (*(self as *mut Counted));
    }
}
impl Clone for Counted {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
            Counted::copy_from(&mut *__v.as_mut_ptr(), self as *const Counted);
            __v.assume_init()
        }
    }
}
#[repr(C)]
#[derive(VaArg, FnPtrArg, CopyAssignUnsafe)]
pub struct NonConst {
    pub mark: i32,
}
impl NonConst {
    pub unsafe fn new(&mut self) {
        (self as *mut Self).write(NonConst { mark: 0 });
    }
    pub unsafe fn new_1(&mut self, o: *mut NonConst) {
        (self as *mut Self).write(NonConst {
            mark: (((*o).mark) + (1)),
        });
    }
    pub unsafe fn new_2(&mut self, o: *const NonConst) {
        (self as *mut Self).write(NonConst {
            mark: (((*o).mark) + (10)),
        });
    }
    pub unsafe fn copy_assign(&mut self, _a0: *const NonConst) -> *mut NonConst {
        self.mark = (*_a0).mark;
        return &mut (*(self as *mut NonConst));
    }
}
impl Clone for NonConst {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<NonConst>::uninit();
            NonConst::new_1(
                &mut *__v.as_mut_ptr(),
                self as *const NonConst as *mut NonConst,
            );
            __v.assume_init()
        }
    }
}
impl Default for NonConst {
    fn default() -> Self {
        unsafe {
            {
                let mut __v = ::std::mem::MaybeUninit::<NonConst>::uninit();
                NonConst::new(&mut *__v.as_mut_ptr());
                __v.assume_init()
            }
        }
    }
}
#[repr(C)]
#[derive(VaArg, FnPtrArg, CppFromUnsafe, CopyAssignUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct Ignored {
    pub v: i32,
}
impl Ignored {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(Ignored { v: v });
    }
    pub unsafe fn copy_from(&mut self, _a0: *const Ignored) {
        (self as *mut Self).write(Ignored { v: -1_i32 });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn copy_assign(&mut self, _a0: *const Ignored) -> *mut Ignored {
        self.v = (*_a0).v;
        return &mut (*(self as *mut Ignored));
    }
}
impl Clone for Ignored {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<Ignored>::uninit();
            Ignored::copy_from(&mut *__v.as_mut_ptr(), self as *const Ignored);
            __v.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, CopyAssignUnsafe, Default)]
pub struct Holder {
    pub c: Counted,
    pub arr: [Counted; 2],
}
impl Holder {
    pub unsafe fn copy_assign(&mut self, _a0: *const Holder) -> *mut Holder {
        (unsafe {
            let _arg0: *const Counted = &(*_a0).c;
            Counted::copy_assign(&mut self.c, _arg0)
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
#[derive(VaArg, FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct Box_int_ {
    pub val: i32,
}
impl Box_int_ {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(Box_int_ { val: v });
    }
    pub unsafe fn copy_from(&mut self, o: *const Box_int_) {
        (self as *mut Self).write(Box_int_ { val: (*o).val });
    }
    pub unsafe fn move_from(&mut self, _a0: *mut Box_int_) {
        (self as *mut Self).write(Box_int_ { val: (*_a0).val });
    }
}
impl Clone for Box_int_ {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<Box_int_>::uninit();
            Box_int_::copy_from(&mut *__v.as_mut_ptr(), self as *const Box_int_);
            __v.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, MoveCtorUnsafe, Default)]
pub struct Owner {
    pub box_: Box_int_,
}
impl Owner {
    pub unsafe fn move_from(&mut self, _a0: *mut Owner) {
        (self as *mut Self).write(Owner {
            box_: {
                let mut __v = ::std::mem::MaybeUninit::<Box_int_>::uninit();
                Box_int_::move_from(&mut *__v.as_mut_ptr(), { &mut (*_a0).box_ });
                __v.assume_init()
            },
        });
    }
}
#[repr(C)]
#[derive(VaArg, FnPtrArg, CppFromUnsafe, CopyAssignUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct OutOfLine {
    pub v: i32,
}
impl OutOfLine {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(OutOfLine { v: v });
    }
    pub unsafe fn copy_from(&mut self, o: *const OutOfLine) {
        (self as *mut Self).write(OutOfLine {
            v: (((*o).v) + (100)),
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn copy_assign(&mut self, _a0: *const OutOfLine) -> *mut OutOfLine {
        self.v = (*_a0).v;
        return &mut (*(self as *mut OutOfLine));
    }
}
impl Clone for OutOfLine {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<OutOfLine>::uninit();
            OutOfLine::copy_from(&mut *__v.as_mut_ptr(), self as *const OutOfLine);
            __v.assume_init()
        }
    }
}
impl OutOfLine {}
#[repr(C)]
#[derive(VaArg, FnPtrArg, CopyAssignUnsafe)]
pub struct Tracked {
    pub copied_from: i32,
}
impl Tracked {
    pub unsafe fn copy_from(&mut self, o: *const Tracked) {
        (self as *mut Self).write(Tracked { copied_from: 0 });
        (*(&raw const (*o).copied_from).cast_mut()).prefix_inc();
    }
    pub unsafe fn copy_assign(&mut self, o: *const Tracked) -> *mut Tracked {
        (*(&raw const (*o).copied_from).cast_mut()).prefix_inc();
        return &mut (*(self as *mut Tracked));
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
            Tracked::copy_from(&mut *__v.as_mut_ptr(), self as *const Tracked);
            __v.assume_init()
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
        let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
        Counted::new(&mut *__v.as_mut_ptr(), { v });
        __v.assume_init()
    };
    return {
        let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
        Counted::copy_from(&mut *__v.as_mut_ptr(), { &c });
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
    let mut a: Counted = {
        let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
        Counted::new(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    };
    let mut b: Counted = {
        let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
        Counted::copy_from(&mut *__v.as_mut_ptr(), { &a });
        __v.assume_init()
    };
    let mut c: Counted = {
        let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
        Counted::copy_from(&mut *__v.as_mut_ptr(), { &a });
        __v.assume_init()
    };
    let mut d: Counted = {
        let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
        Counted::copy_from(&mut *__v.as_mut_ptr(), { &a });
        __v.assume_init()
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (3)));
    assert!((((b.v) == (1)) && ((c.v) == (1))) && ((d.v) == (1)));
    assert!(
        ((unsafe {
            by_value_2({
                let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
                Counted::copy_from(&mut *__v.as_mut_ptr(), { &a });
                __v.assume_init()
            })
        }) == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (4)));
    let mut e: Counted = (unsafe { make_3(5) });
    assert!(((e.v) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    let mut f: Counted = {
        let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
        Counted::new(&mut *__v.as_mut_ptr(), { 6 });
        __v.assume_init()
    };
    assert!(((f.v) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    let g: Counted = {
        let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
        Counted::new(&mut *__v.as_mut_ptr(), { 7 });
        __v.assume_init()
    };
    let mut h: Counted = {
        let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
        Counted::copy_from(&mut *__v.as_mut_ptr(), { &g });
        __v.assume_init()
    };
    assert!(((h.v) == (7)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (6)));
    let mut hold: Holder = Holder {
        c: {
            let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
            Counted::new(&mut *__v.as_mut_ptr(), { 8 });
            __v.assume_init()
        },
        arr: [
            {
                let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
                Counted::new(&mut *__v.as_mut_ptr(), { 9 });
                __v.assume_init()
            },
            {
                let mut __v = ::std::mem::MaybeUninit::<Counted>::uninit();
                Counted::new(&mut *__v.as_mut_ptr(), { 10 });
                __v.assume_init()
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
        let mut __v = ::std::mem::MaybeUninit::<Ignored>::uninit();
        Ignored::new(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    };
    let mut i2: Ignored = {
        let mut __v = ::std::mem::MaybeUninit::<Ignored>::uninit();
        Ignored::copy_from(&mut *__v.as_mut_ptr(), { &i1 });
        __v.assume_init()
    };
    assert!(((i1.v) == (1)) && ((i2.v) == (-1_i32)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (11)));
    let mut o: Owner = Owner {
        box_: {
            let mut __v = ::std::mem::MaybeUninit::<Box_int_>::uninit();
            Box_int_::new(&mut *__v.as_mut_ptr(), { 3 });
            __v.assume_init()
        },
    };
    let mut o2: Owner = {
        let mut __v = ::std::mem::MaybeUninit::<Owner>::uninit();
        Owner::move_from(&mut *__v.as_mut_ptr(), { &mut o });
        __v.assume_init()
    };
    assert!(((o2.box_.val) == (3)));
    let mut ol1: OutOfLine = {
        let mut __v = ::std::mem::MaybeUninit::<OutOfLine>::uninit();
        OutOfLine::new(&mut *__v.as_mut_ptr(), { 5 });
        __v.assume_init()
    };
    let mut ol2: OutOfLine = {
        let mut __v = ::std::mem::MaybeUninit::<OutOfLine>::uninit();
        OutOfLine::copy_from(&mut *__v.as_mut_ptr(), { &ol1 });
        __v.assume_init()
    };
    assert!(((ol2.v) == (105)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (12)));
    let mut n: NonConst = {
        let mut __v = ::std::mem::MaybeUninit::<NonConst>::uninit();
        NonConst::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    let mut n1: NonConst = {
        let mut __v = ::std::mem::MaybeUninit::<NonConst>::uninit();
        NonConst::new_1(&mut *__v.as_mut_ptr(), { &mut n });
        __v.assume_init()
    };
    let cn: NonConst = {
        let mut __v = ::std::mem::MaybeUninit::<NonConst>::uninit();
        NonConst::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    let mut n2: NonConst = {
        let mut __v = ::std::mem::MaybeUninit::<NonConst>::uninit();
        NonConst::new_2(&mut *__v.as_mut_ptr(), { &cn });
        __v.assume_init()
    };
    assert!(((n1.mark) == (1)));
    assert!(((n2.mark) == (10)));
    let mut t1: Tracked = <Tracked>::default();
    let mut t2: Tracked = {
        let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
        Tracked::copy_from(&mut *__v.as_mut_ptr(), { &t1 });
        __v.assume_init()
    };
    (unsafe { Tracked::copy_assign(&mut t2, &t1) });
    assert!(((t1.copied_from) == (2)));
    let ct: Tracked = <Tracked>::default();
    let mut t3: Tracked = {
        let mut __v = ::std::mem::MaybeUninit::<Tracked>::uninit();
        Tracked::copy_from(&mut *__v.as_mut_ptr(), { &ct });
        __v.assume_init()
    };
    (unsafe { touch_1((&ct as *const Tracked)) });
    assert!(((ct.copied_from) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
}
