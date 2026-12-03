extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct Guard {
    pub digit: i32,
}
impl DestructibleUnsafe for Guard {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*this).digit)) });
    }
}
impl ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut bool) {
        let this = this.as_ptr() as *mut Guard;
        to.write((((*this).digit) != (0)));
        return;
    }
}
impl ConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut i8) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut u8) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut i16) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut u16) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut i32) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut u32) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut i64) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut u64) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut i128) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut u128) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut isize) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut usize) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut f32) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<Guard>>> for Guard {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Guard>>, to: *mut f64) {
        unsafe {
            let mut __v: bool = false;
            Guard::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
pub unsafe fn step_0(i: *mut i32) {
    (unsafe { libc::printf(c"9 ".as_ptr() as *const libc::c_char) });
    (*i).prefix_inc();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { libc::printf(c"normal/continue: ".as_ptr() as *const libc::c_char) });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut first: Guard = Guard { digit: 1 };
                let _dtor_first = std::mem::DropGuard::new(&raw mut first, |__p| unsafe {
                    DestructibleUnsafe::destroy(__p)
                });
                let mut second: Guard = Guard { digit: 2 };
                let _dtor_second = std::mem::DropGuard::new(&raw mut second, |__p| unsafe {
                    DestructibleUnsafe::destroy(__p)
                });
                if ((i) == (0)) {
                    break 'for_body;
                }
            }
            (unsafe { step_0(&mut i) });
        }
    }
    (unsafe { libc::printf(c"\nbreak: ".as_ptr() as *const libc::c_char) });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut g: Guard = Guard { digit: 3 };
                let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
                    DestructibleUnsafe::destroy(__p)
                });
                break 'loop_;
            }
            (unsafe { step_0(&mut i) });
        }
    }
    (unsafe { libc::printf(c"\nnested for: ".as_ptr() as *const libc::c_char) });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (1)) {
            'for_body: {
                let mut outer: Guard = Guard { digit: 4 };
                let _dtor_outer = std::mem::DropGuard::new(&raw mut outer, |__p| unsafe {
                    DestructibleUnsafe::destroy(__p)
                });
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (2)) {
                        'for_body: {
                            let mut inner: Guard = Guard { digit: 5 };
                            let _dtor_inner =
                                std::mem::DropGuard::new(&raw mut inner, |__p| unsafe {
                                    DestructibleUnsafe::destroy(__p)
                                });
                            if ((j) == (0)) {
                                break 'for_body;
                            }
                            break 'loop_;
                        }
                        (unsafe { step_0(&mut j) });
                    }
                }
                break 'for_body;
            }
            (unsafe { step_0(&mut i) });
        }
    }
    (unsafe { libc::printf(c"\ninner while/do/range: ".as_ptr() as *const libc::c_char) });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (1)) {
            'for_body: {
                let mut outer: Guard = Guard { digit: 4 };
                let _dtor_outer = std::mem::DropGuard::new(&raw mut outer, |__p| unsafe {
                    DestructibleUnsafe::destroy(__p)
                });
                let mut j: i32 = 0;
                'loop_: while ((*j.prefix_inc()) < (3)) {
                    let mut inner: Guard = Guard { digit: 5 };
                    let _dtor_inner = std::mem::DropGuard::new(&raw mut inner, |__p| unsafe {
                        DestructibleUnsafe::destroy(__p)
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
                        DestructibleUnsafe::destroy(__p)
                    });
                    continue 'loop_;
                }
                let mut values: [i32; 2] = [1, 2];
                'loop_: for value in IterRange::new(
                    values.as_mut_ptr(),
                    values.as_mut_ptr().offset((2_i64) as isize),
                ) {
                    let mut value: i32 = (*value);
                    let mut inner: Guard = Guard { digit: value };
                    let _dtor_inner = std::mem::DropGuard::new(&raw mut inner, |__p| unsafe {
                        DestructibleUnsafe::destroy(__p)
                    });
                    if ((value) == (1)) {
                        continue 'loop_;
                    }
                    break;
                }
                break 'for_body;
            }
            (unsafe { step_0(&mut i) });
        }
    }
    (unsafe { libc::printf(c"\ncondition: ".as_ptr() as *const libc::c_char) });
    {
        let mut i: i32 = 2;
        'loop_: loop {
            let mut condition: Guard = Guard { digit: i };
            let _dtor_condition = std::mem::DropGuard::new(&raw mut condition, |__p| unsafe {
                DestructibleUnsafe::destroy(__p)
            });
            if !({
                let mut __v: bool = false;
                Guard::conversion_function(LvalueRefUnsafe::bind(&mut condition), &raw mut __v);
                __v
            }) {
                break;
            }
            'for_body: {
                let mut body: Guard = Guard { digit: 4 };
                let _dtor_body = std::mem::DropGuard::new(&raw mut body, |__p| unsafe {
                    DestructibleUnsafe::destroy(__p)
                });
                if ((i) == (2)) {
                    break 'for_body;
                }
            }
            {
                i.prefix_dec();
                (unsafe {
                    libc::printf(c"inc%d ".as_ptr() as *const libc::c_char, (condition.digit))
                })
            };
        }
    }
    (unsafe { libc::printf(c"\ninit/noncompound: ".as_ptr() as *const libc::c_char) });
    let mut i: i32 = 0;
    {
        let mut init: Guard = Guard { digit: 5 };
        let _dtor_init = std::mem::DropGuard::new(&raw mut init, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut body: Guard = Guard { digit: 6 };
                let _dtor_body = std::mem::DropGuard::new(&raw mut body, |__p| unsafe {
                    DestructibleUnsafe::destroy(__p)
                });
            }
            (unsafe { step_0(&mut i) });
        }
    }
    (unsafe { libc::printf(c"\nno increment: ".as_ptr() as *const libc::c_char) });
    {
        let mut j: i32 = 0;
        'loop_: while ((j) < (2)) {
            let mut g: Guard = Guard {
                digit: (*j.prefix_inc()),
            };
            let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
                DestructibleUnsafe::destroy(__p)
            });
            continue 'loop_;
        }
    }
    (unsafe { libc::printf(c"\n".as_ptr() as *const libc::c_char) });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
