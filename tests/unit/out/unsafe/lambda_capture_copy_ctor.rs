#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Counted {
    pub copies: i32,
    pub moves: i32,
}
impl Counted {
    pub unsafe fn constructor_1(self: *mut Self) {
        self.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(self: *mut Self, o: LvalueRef<Const<Counted>>) {
        let o = (o.as_ptr() as *const Counted);
        (&raw mut (*self).copies).write((((*o).copies) + (1)));
        (&raw mut (*self).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(self: *mut Self, o: RvalueRef<Counted>) {
        let o = (o.as_ptr() as *mut Counted);
        (&raw mut (*self).copies).write((*o).copies);
        (&raw mut (*self).moves).write((((*o).moves) + (1)));
    }
}
impl Default for Counted {
    fn default() -> Self {
        unsafe {
            Counted {
                copies: 0,
                moves: 0,
            }
        }
    }
}
pub static mut drops_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Dropped {}
impl Dropped {
    pub unsafe fn constructor_1(self: *mut Self) {
        self.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(self: *mut Self, _a0: LvalueRef<Const<Dropped>>) {
        let _a0 = (_a0.as_ptr() as *const Dropped);
    }
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<Dropped>) {
        let _a0 = (_a0.as_ptr() as *mut Dropped);
    }
}
impl Destructible for Dropped {
    unsafe fn destroy(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut Dropped);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)).postfix_inc();
    }
}
impl Default for Dropped {
    fn default() -> Self {
        unsafe { Dropped {} }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: Counted = <Counted>::default();
    let mut f: FnPtr<fn() -> i32> = lambda!(
        {
            #[copy_constructor(Counted::constructor_2)]
            #[move_constructor(Counted::constructor_3)]
            let c: Counted = {
                let mut __v: Counted = ZeroInitialization::zero_init();
                Counted::constructor_2(&raw mut __v, LvalueRef::bind(&c));
                __v
            };
        },
        || -> i32 {
            return (((c.copies) * (10)) + (c.moves));
        }
    );
    assert!(((f.call()) == (10)));
    let mut g: FnPtr<fn() -> i32> = f.copy_from();
    assert!(((g.call()) == (20)));
    assert!(((f.call()) == (10)));
    let mut h: FnPtr<fn() -> i32> = f.move_from();
    assert!(((h.call()) == (11)));
    let mut returned: i32 = {
        temporary!(__tmp_0: Counted = ZeroInitialization::zero_init());
        (*temporary!(
            __tmp_0,
            lambda!(
                {
                    #[copy_constructor(Counted::constructor_2)]
                    #[move_constructor(Counted::constructor_3)]
                    let c: Counted = {
                        let mut __v: Counted = ZeroInitialization::zero_init();
                        Counted::constructor_2(&raw mut __v, LvalueRef::bind(&c));
                        __v
                    };
                },
                |__return: *mut Counted| {
                    Counted::constructor_2(__return, LvalueRef::bind(&c));
                    return;
                }
            )
            .call(&raw mut __tmp_0,)
        ))
        .copies
    };
    assert!(((returned) == (2)));
    let mut arr: [Counted; 2] = std::array::from_fn::<_, 2, _>(|_| <Counted>::default());
    let mut a: FnPtr<fn() -> i32> = lambda!(
        {
            #[copy_constructor(Counted::constructor_2, 2)]
            #[move_constructor(Counted::constructor_3, 2)]
            let arr: [Counted; 2] = {
                let mut __v: [Counted; 2] = ZeroInitialization::zero_init();
                for __tmp_1 in 0..2 {
                    Counted::constructor_2(
                        &raw mut (*&raw mut __v)[__tmp_1],
                        LvalueRef::bind(&arr[(__tmp_1)]),
                    );
                }
                __v
            };
        },
        || -> i32 {
            return ((arr[(0) as usize].copies) + (arr[(1) as usize].copies));
        }
    );
    assert!(((a.call()) == (2)));
    let mut a2: FnPtr<fn() -> i32> = a.copy_from();
    assert!(((a2.call()) == (4)));
    let mut a3: FnPtr<fn() -> i32> = a.move_from();
    assert!(((a3.call()) == (2)));
    {
        let mut m: FnPtr<fn()> = lambda!(
            {
                #[copy_constructor(Dropped::constructor_2)]
                #[move_constructor(Dropped::constructor_3)]
                let d: Dropped = <Dropped>::default();
            },
            || {}
        );
        let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        let mut m2: FnPtr<fn()> = m.move_from();
        let _dtor_m2 = std::mem::DropGuard::new(&raw mut m2, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)) == (2)));
    {
        let mut k: FnPtr<fn()> = lambda!(
            {
                #[copy_constructor(Dropped::constructor_2)]
                #[move_constructor(Dropped::constructor_3)]
                let d: Dropped = <Dropped>::default();
            },
            || {}
        );
        let _dtor_k = std::mem::DropGuard::new(&raw mut k, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        let mut k2: FnPtr<fn()> = k.copy_from();
        let _dtor_k2 = std::mem::DropGuard::new(&raw mut k2, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)) == (4)));
    {
        let mut inner: FnPtr<fn()> = lambda!(
            {
                #[copy_constructor(Dropped::constructor_2)]
                #[move_constructor(Dropped::constructor_3)]
                let d: Dropped = <Dropped>::default();
            },
            || {}
        );
        let _dtor_inner = std::mem::DropGuard::new(&raw mut inner, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        let mut outer: FnPtr<fn()> = lambda!(
            {
                let inner: FnPtr<fn()> = inner.copy_from();
            },
            || {}
        );
        let _dtor_outer = std::mem::DropGuard::new(&raw mut outer, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut drops_0)) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const drops_0);
}
