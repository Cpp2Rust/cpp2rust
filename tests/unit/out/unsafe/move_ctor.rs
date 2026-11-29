extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(MoveOnly { v: v });
    }
    pub unsafe fn move_from(&mut self, o: *mut MoveOnly) {
        (self as *mut Self).write(MoveOnly { v: (*o).v });
        (*o).v = 0;
    }
}
#[repr(C)]
#[derive(FnPtrArg)]
pub struct ConstMove {
    pub mark: i32,
}
impl ConstMove {
    pub unsafe fn new(&mut self) {
        (self as *mut Self).write(ConstMove { mark: 0 });
    }
    pub unsafe fn new_1(&mut self, o: *mut ConstMove) {
        (self as *mut Self).write(ConstMove {
            mark: (((*o).mark) + (1)),
        });
    }
    pub unsafe fn new_2(&mut self, o: *const ConstMove) {
        (self as *mut Self).write(ConstMove {
            mark: (((*o).mark) + (10)),
        });
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        unsafe {
            {
                let mut __v = ::std::mem::MaybeUninit::<ConstMove>::uninit();
                ConstMove::new(&mut *__v.as_mut_ptr());
                __v.assume_init()
            }
        }
    }
}
#[repr(C)]
#[derive(VaArg, FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct ThrowingMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl ThrowingMove {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(ThrowingMove {
            v: v,
            copies: 0,
            moves: 0,
        });
    }
    pub unsafe fn copy_from(&mut self, o: *const ThrowingMove) {
        (self as *mut Self).write(ThrowingMove {
            v: (*o).v,
            copies: (((*o).copies) + (1)),
            moves: (*o).moves,
        });
    }
    pub unsafe fn move_from(&mut self, o: *mut ThrowingMove) {
        (self as *mut Self).write(ThrowingMove {
            v: (*o).v,
            copies: (*o).copies,
            moves: (((*o).moves) + (1)),
        });
        (*o).v = 0;
    }
}
impl Clone for ThrowingMove {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<ThrowingMove>::uninit();
            ThrowingMove::copy_from(&mut *__v.as_mut_ptr(), self as *const ThrowingMove);
            __v.assume_init()
        }
    }
}
#[repr(C)]
#[derive(VaArg, FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct NoexceptMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl NoexceptMove {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(NoexceptMove {
            v: v,
            copies: 0,
            moves: 0,
        });
    }
    pub unsafe fn copy_from(&mut self, o: *const NoexceptMove) {
        (self as *mut Self).write(NoexceptMove {
            v: (*o).v,
            copies: (((*o).copies) + (1)),
            moves: (*o).moves,
        });
    }
    pub unsafe fn move_from(&mut self, o: *mut NoexceptMove) {
        (self as *mut Self).write(NoexceptMove {
            v: (*o).v,
            copies: (*o).copies,
            moves: (((*o).moves) + (1)),
        });
        (*o).v = 0;
    }
}
impl Clone for NoexceptMove {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v = ::std::mem::MaybeUninit::<NoexceptMove>::uninit();
            NoexceptMove::copy_from(&mut *__v.as_mut_ptr(), self as *const NoexceptMove);
            __v.assume_init()
        }
    }
}
pub unsafe fn by_value_0(mut m: MoveOnly) -> i32 {
    return m.v;
}
pub unsafe fn make_1(mut v: i32) -> MoveOnly {
    let mut m: MoveOnly = {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::new(&mut *__v.as_mut_ptr(), { v });
        __v.assume_init()
    };
    return {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::move_from(&mut *__v.as_mut_ptr(), { &mut m });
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
    let mut a: MoveOnly = {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::new(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    };
    let mut b: MoveOnly = {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::move_from(&mut *__v.as_mut_ptr(), { &mut a });
        __v.assume_init()
    };
    assert!(((b.v) == (1)));
    assert!(((a.v) == (0)));
    let mut c: MoveOnly = {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::move_from(&mut *__v.as_mut_ptr(), { &mut b });
        __v.assume_init()
    };
    assert!(((c.v) == (1)));
    assert!(((b.v) == (0)));
    let mut d: MoveOnly = {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::move_from(&mut *__v.as_mut_ptr(), { &mut c });
        __v.assume_init()
    };
    assert!(((d.v) == (1)));
    assert!(((c.v) == (0)));
    let mut e: MoveOnly = (unsafe { make_1(5) });
    assert!(((e.v) == (5)));
    assert!(
        ((unsafe {
            by_value_0({
                let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
                MoveOnly::new(&mut *__v.as_mut_ptr(), { 6 });
                __v.assume_init()
            })
        }) == (6))
    );
    assert!(
        ((unsafe {
            by_value_0({
                let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
                MoveOnly::move_from(&mut *__v.as_mut_ptr(), { &mut e });
                __v.assume_init()
            })
        }) == (5))
    );
    assert!(((e.v) == (0)));
    let mut vec_: Vec<MoveOnly> = Vec::new();
    {
        let __a1 = {
            let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
            MoveOnly::new(&mut *__v.as_mut_ptr(), { 7 });
            __v.assume_init()
        };
        vec_.push(__a1)
    };
    let mut f: MoveOnly = {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::new(&mut *__v.as_mut_ptr(), { 8 });
        __v.assume_init()
    };
    {
        let __a1 = {
            let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
            MoveOnly::move_from(&mut *__v.as_mut_ptr(), { &mut f });
            __v.assume_init()
        };
        vec_.push(__a1)
    };
    assert!(((vec_[(0_usize)].v) == (7)) && ((vec_[(1_usize)].v) == (8)));
    assert!(((f.v) == (0)));
    let mut m: ConstMove = {
        let mut __v = ::std::mem::MaybeUninit::<ConstMove>::uninit();
        ConstMove::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    let mut m1: ConstMove = {
        let mut __v = ::std::mem::MaybeUninit::<ConstMove>::uninit();
        ConstMove::new_1(&mut *__v.as_mut_ptr(), { &mut m });
        __v.assume_init()
    };
    let cm: ConstMove = {
        let mut __v = ::std::mem::MaybeUninit::<ConstMove>::uninit();
        ConstMove::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    let mut m2: ConstMove = {
        let mut __v = ::std::mem::MaybeUninit::<ConstMove>::uninit();
        ConstMove::new_2(&mut *__v.as_mut_ptr(), { &cm });
        __v.assume_init()
    };
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    let mut t: ThrowingMove = {
        let mut __v = ::std::mem::MaybeUninit::<ThrowingMove>::uninit();
        ThrowingMove::new(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    };
    let mut t1: ThrowingMove = {
        let mut __v = ::std::mem::MaybeUninit::<ThrowingMove>::uninit();
        ThrowingMove::copy_from(&mut *__v.as_mut_ptr(), { &t });
        __v.assume_init()
    };
    assert!(((t1.v) == (1)));
    assert!(((t1.copies) == (1)));
    assert!(((t1.moves) == (0)));
    assert!(((t.v) == (1)));
    let mut n: NoexceptMove = {
        let mut __v = ::std::mem::MaybeUninit::<NoexceptMove>::uninit();
        NoexceptMove::new(&mut *__v.as_mut_ptr(), { 2 });
        __v.assume_init()
    };
    let mut n1: NoexceptMove = {
        let mut __v = ::std::mem::MaybeUninit::<NoexceptMove>::uninit();
        NoexceptMove::move_from(&mut *__v.as_mut_ptr(), { &mut n });
        __v.assume_init()
    };
    assert!(((n1.v) == (2)));
    assert!(((n1.copies) == (0)));
    assert!(((n1.moves) == (1)));
    assert!(((n.v) == (0)));
    let mut g: MoveOnly = {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::new(&mut *__v.as_mut_ptr(), { 3 });
        __v.assume_init()
    };
    let mut g1: MoveOnly = {
        let mut __v = ::std::mem::MaybeUninit::<MoveOnly>::uninit();
        MoveOnly::move_from(&mut *__v.as_mut_ptr(), { &mut g });
        __v.assume_init()
    };
    assert!(((g1.v) == (3)));
    assert!(((g.v) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
