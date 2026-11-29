extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, MoveCtorUnsafe, CppFromUnsafe, MoveAssignUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct NoCopy {
    pub v: i32,
}
impl NoCopy {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(NoCopy { v: v });
    }
    pub unsafe fn move_from(&mut self, o: *mut NoCopy) {
        (self as *mut Self).write(NoCopy { v: (*o).v });
        (*o).v = 0;
    }
    pub unsafe fn move_assign(&mut self, o: *mut NoCopy) -> *mut NoCopy {
        self.v = (*o).v;
        (*o).v = 0;
        return &mut (*(self as *mut NoCopy));
    }
}
#[repr(C)]
#[derive(FnPtrArg, MoveCtorUnsafe, MoveAssignUnsafe)]
pub struct PrivateCopy {
    pub v: i32,
}
impl PrivateCopy {
    pub unsafe fn new(&mut self) {
        (self as *mut Self).write(PrivateCopy { v: 0 });
    }
    pub unsafe fn move_from(&mut self, o: *mut PrivateCopy) {
        (self as *mut Self).write(PrivateCopy { v: (*o).v });
        (*o).v = 0;
    }
    pub unsafe fn move_assign(&mut self, o: *mut PrivateCopy) -> *mut PrivateCopy {
        self.v = (*o).v;
        (*o).v = 0;
        return &mut (*(self as *mut PrivateCopy));
    }
}
impl Default for PrivateCopy {
    fn default() -> Self {
        unsafe {
            {
                let mut __v = ::std::mem::MaybeUninit::<PrivateCopy>::uninit();
                PrivateCopy::new(&mut *__v.as_mut_ptr());
                __v.assume_init()
            }
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg)]
pub struct Immovable {
    pub v: i32,
}
impl Immovable {
    pub unsafe fn new(&mut self) {
        (self as *mut Self).write(Immovable { v: 0 });
    }
}
impl Default for Immovable {
    fn default() -> Self {
        unsafe {
            {
                let mut __v = ::std::mem::MaybeUninit::<Immovable>::uninit();
                Immovable::new(&mut *__v.as_mut_ptr());
                __v.assume_init()
            }
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, MoveCtorUnsafe, MoveAssignUnsafe, Default)]
pub struct Container {
    pub inner: NoCopy,
    pub tag: i32,
}
impl Container {
    pub unsafe fn move_from(&mut self, _a0: *mut Container) {
        (self as *mut Self).write(Container {
            inner: {
                let mut __v = ::std::mem::MaybeUninit::<NoCopy>::uninit();
                NoCopy::move_from(&mut *__v.as_mut_ptr(), { &mut (*_a0).inner });
                __v.assume_init()
            },
            tag: (*_a0).tag,
        });
    }
    pub unsafe fn move_assign(&mut self, _a0: *mut Container) -> *mut Container {
        (unsafe {
            let _o: *mut NoCopy = &mut (*_a0).inner;
            NoCopy::move_assign(&mut self.inner, _o)
        });
        self.tag = (*_a0).tag;
        return &mut (*(self as *mut Container));
    }
}
#[repr(C)]
#[derive(FnPtrArg, MoveCtorUnsafe, MoveAssignUnsafe, Default)]
pub struct VecHolder {
    pub items: Vec<NoCopy>,
}
impl VecHolder {
    pub unsafe fn move_from(&mut self, _a0: *mut VecHolder) {
        (self as *mut Self).write(VecHolder {
            items: std::mem::take(&mut (*_a0).items),
        });
    }
    pub unsafe fn move_assign(&mut self, _a0: *mut VecHolder) -> *mut VecHolder {
        {
            self.items = std::mem::take(&mut (*_a0).items);
        };
        return &mut (*(self as *mut VecHolder));
    }
}
pub unsafe fn bump_0(mut p: *mut NoCopy) {
    (*p).v.postfix_inc();
}
pub unsafe fn bump_ref_1(r: *mut Immovable) {
    (*r).v.postfix_inc();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: NoCopy = {
        let mut __v = ::std::mem::MaybeUninit::<NoCopy>::uninit();
        NoCopy::new(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    };
    let mut b: NoCopy = {
        let mut __v = ::std::mem::MaybeUninit::<NoCopy>::uninit();
        NoCopy::move_from(&mut *__v.as_mut_ptr(), { &mut a });
        __v.assume_init()
    };
    assert!(((b.v) == (1)) && ((a.v) == (0)));
    (unsafe { NoCopy::move_assign(&mut a, &mut b) });
    assert!(((a.v) == (1)) && ((b.v) == (0)));
    (unsafe { bump_0((&mut a as *mut NoCopy)) });
    assert!(((a.v) == (2)));
    let mut p: PrivateCopy = {
        let mut __v = ::std::mem::MaybeUninit::<PrivateCopy>::uninit();
        PrivateCopy::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    p.v = 3;
    let mut q: PrivateCopy = {
        let mut __v = ::std::mem::MaybeUninit::<PrivateCopy>::uninit();
        PrivateCopy::move_from(&mut *__v.as_mut_ptr(), { &mut p });
        __v.assume_init()
    };
    assert!(((q.v) == (3)) && ((p.v) == (0)));
    (unsafe { PrivateCopy::move_assign(&mut p, &mut q) });
    assert!(((p.v) == (3)) && ((q.v) == (0)));
    let mut im: Immovable = {
        let mut __v = ::std::mem::MaybeUninit::<Immovable>::uninit();
        Immovable::new(&mut *__v.as_mut_ptr());
        __v.assume_init()
    };
    im.v = 4;
    (unsafe { bump_ref_1(&mut im) });
    let mut pim: *mut Immovable = (&mut im as *mut Immovable);
    assert!((((*pim).v) == (5)));
    let mut c: Container = Container {
        inner: {
            let mut __v = ::std::mem::MaybeUninit::<NoCopy>::uninit();
            NoCopy::new(&mut *__v.as_mut_ptr(), { 6 });
            __v.assume_init()
        },
        tag: 7,
    };
    let mut d: Container = {
        let mut __v = ::std::mem::MaybeUninit::<Container>::uninit();
        Container::move_from(&mut *__v.as_mut_ptr(), { &mut c });
        __v.assume_init()
    };
    assert!((((d.inner.v) == (6)) && ((d.tag) == (7))) && ((c.inner.v) == (0)));
    let mut h: VecHolder = <VecHolder>::default();
    let mut h2: VecHolder = {
        let mut __v = ::std::mem::MaybeUninit::<VecHolder>::uninit();
        VecHolder::move_from(&mut *__v.as_mut_ptr(), { &mut h });
        __v.assume_init()
    };
    assert!(((h2.items.len()) == (0_usize)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
