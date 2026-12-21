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
#[derive(TypeTraits, CppRecord)]
pub struct Owner {
    pub p: *mut i32,
}
impl Owner {
    pub unsafe fn constructor_1(self: *mut Self, mut v: i32) {
        (&raw mut (*self).p).write((Box::leak(Box::new(v)) as *mut i32));
    }
    pub unsafe fn constructor_3(self: *mut Self, o: RvalueRef<Owner>) {
        let o = (o.as_ptr() as *mut Owner);
        (&raw mut (*self).p).write((*o).p);
        (*o).p = std::ptr::null_mut();
    }
    pub unsafe fn take(self: LvalueRef<Self>) -> FnPtr<fn() -> i32> {
        let this = (self.as_ptr() as *mut Owner);
        return lambda!(
            {
                #[move_constructor(Owner::constructor_3)]
                let self_: Owner = {
                    let mut __v: Owner = ZeroInitialization::zero_init();
                    Owner::constructor_3(&raw mut __v, RvalueRef::bind(&mut (*this)));
                    __v
                };
            },
            || -> i32 {
                return (*self_.p);
            }
        );
    }
}
impl Destructible for Owner {
    unsafe fn destroy(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut Owner);
        {
            let __p = (*this).p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(o, Owner::constructor_1(5));
    let mut f: FnPtr<fn() -> i32> = lambda!(
        {
            #[move_constructor(Owner::constructor_3)]
            let h: Owner = {
                let mut __v: Owner = ZeroInitialization::zero_init();
                Owner::constructor_3(&raw mut __v, RvalueRef::bind(&mut o));
                __v
            };
        },
        || -> i32 {
            return (*h.p);
        }
    );
    let _dtor_f = std::mem::DropGuard::new(&raw mut f, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(((o.p).is_null()));
    assert!(((f.call()) == (5)));
    let mut g: FnPtr<fn() -> i32> = f.move_from();
    let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(((g.call()) == (5)));
    let mut total: i32 = 0;
    let mut consume: FnPtr<fn()> = lambda!(
        {
            #[move_constructor(Owner::constructor_3)]
            let h: Owner = {
                let mut __v: Owner = ZeroInitialization::zero_init();
                Owner::constructor_1(&raw mut __v, 7);
                __v
            };
            let total: *mut i32 = &mut total;
        },
        || {
            (*total) += (*h.p);
            (*h.p) = 0;
        }
    );
    let _dtor_consume = std::mem::DropGuard::new(&raw mut consume, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    consume.call();
    consume.call();
    assert!(((total) == (7)));
    object!(o2, Owner::constructor_1(9));
    let mut t: FnPtr<fn() -> i32> = (&raw mut o2).bind_lvalue().take();
    let _dtor_t = std::mem::DropGuard::new(&raw mut t, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(((o2.p).is_null()));
    assert!(((t.call()) == (9)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
