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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Guard {
    pub digit: i32,
}
impl Guard {
    pub unsafe fn to_bool(self: LvalueRef<Const<Self>>) -> bool {
        let this = (self.as_ptr() as *const Guard);
        return (((*this).digit) != (0));
    }
}
impl Destructible for Guard {
    unsafe fn destroy(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut Guard);
        libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*this).digit));
    }
}
pub unsafe fn step_0(i: LvalueRef<i32>) {
    let i = (i.as_ptr() as *mut i32);
    libc::printf(c"9 ".as_ptr() as *const libc::c_char);
    (*i).prefix_inc();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(c"normal/continue: ".as_ptr() as *const libc::c_char);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut first: Guard = Guard { digit: 1 };
                let _dtor_first = std::mem::DropGuard::new(&raw mut first, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                let mut second: Guard = Guard { digit: 2 };
                let _dtor_second = std::mem::DropGuard::new(&raw mut second, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                if ((i) == (0)) {
                    break 'for_body;
                }
            }
            step_0(LvalueRef::bind(&mut i));
        }
    }
    libc::printf(c"\nbreak: ".as_ptr() as *const libc::c_char);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut g: Guard = Guard { digit: 3 };
                let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                break 'loop_;
            }
            step_0(LvalueRef::bind(&mut i));
        }
    }
    libc::printf(c"\nnested for: ".as_ptr() as *const libc::c_char);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (1)) {
            'for_body: {
                let mut outer: Guard = Guard { digit: 4 };
                let _dtor_outer = std::mem::DropGuard::new(&raw mut outer, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (2)) {
                        'for_body: {
                            let mut inner: Guard = Guard { digit: 5 };
                            let _dtor_inner =
                                std::mem::DropGuard::new(&raw mut inner, |__p| unsafe {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                                });
                            if ((j) == (0)) {
                                break 'for_body;
                            }
                            break 'loop_;
                        }
                        step_0(LvalueRef::bind(&mut j));
                    }
                }
                break 'for_body;
            }
            step_0(LvalueRef::bind(&mut i));
        }
    }
    libc::printf(c"\ninner while/do/range: ".as_ptr() as *const libc::c_char);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (1)) {
            'for_body: {
                let mut outer: Guard = Guard { digit: 4 };
                let _dtor_outer = std::mem::DropGuard::new(&raw mut outer, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                let mut j: i32 = 0;
                'loop_: while ((*j.prefix_inc()) < (3)) {
                    let mut inner: Guard = Guard { digit: 5 };
                    let _dtor_inner = std::mem::DropGuard::new(&raw mut inner, |__p| unsafe {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                    });
                    if ((j) == (1)) {
                        continue 'loop_;
                    }
                    break;
                }
                let mut __do_while = true;
                'loop_: while __do_while || (false) {
                    __do_while = false;
                    let mut inner: Guard = Guard { digit: 6 };
                    let _dtor_inner = std::mem::DropGuard::new(&raw mut inner, |__p| unsafe {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                    });
                    continue 'loop_;
                }
                let mut values: [i32; 2] = [1, 2];
                {
                    let mut __begin2: *mut i32 = values.as_mut_ptr();
                    let mut __end2: *mut i32 = values.as_mut_ptr().offset((2_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut value: i32 = (*__begin2);
                        let mut inner: Guard = Guard { digit: value };
                        let _dtor_inner = std::mem::DropGuard::new(&raw mut inner, |__p| unsafe {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                        });
                        if ((value) == (1)) {
                            continue 'loop_;
                        }
                        break;
                    }
                }
                break 'for_body;
            }
            step_0(LvalueRef::bind(&mut i));
        }
    }
    libc::printf(c"\ncondition: ".as_ptr() as *const libc::c_char);
    {
        let mut i: i32 = 2;
        'loop_: loop {
            let mut condition: Guard = Guard { digit: i };
            let _dtor_condition = std::mem::DropGuard::new(&raw mut condition, |__p| unsafe {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            });
            if !((&raw const condition).bind_lvalue_const().to_bool()) {
                break;
            }
            'for_body: {
                let mut body: Guard = Guard { digit: 4 };
                let _dtor_body = std::mem::DropGuard::new(&raw mut body, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                if ((i) == (2)) {
                    break 'for_body;
                }
            }
            {
                i.prefix_dec();
                libc::printf(c"inc%d ".as_ptr() as *const libc::c_char, (condition.digit))
            };
        }
    }
    libc::printf(c"\ninit/noncompound: ".as_ptr() as *const libc::c_char);
    let mut i: i32 = 0;
    {
        let mut init: Guard = Guard { digit: 5 };
        let _dtor_init = std::mem::DropGuard::new(&raw mut init, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut body: Guard = Guard { digit: 6 };
                let _dtor_body = std::mem::DropGuard::new(&raw mut body, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
            }
            step_0(LvalueRef::bind(&mut i));
        }
    }
    libc::printf(c"\nno increment: ".as_ptr() as *const libc::c_char);
    {
        let mut j: i32 = 0;
        'loop_: while ((j) < (2)) {
            let mut g: Guard = Guard {
                digit: (*j.prefix_inc()),
            };
            let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            });
            continue 'loop_;
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
