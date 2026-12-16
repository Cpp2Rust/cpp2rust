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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Sorted__lambda_at_lambda_decltype_type_cpp_22_18__ {
    pub items: [i32; 4],
    pub size: i32,
    pub cmp: FnPtr<fn(i32, i32) -> bool>,
}
impl Sorted__lambda_at_lambda_decltype_type_cpp_22_18__ {
    pub unsafe fn insert(
        this: LvalueRef<Sorted__lambda_at_lambda_decltype_type_cpp_22_18__>,
        mut v: i32,
    ) {
        let this = (this.as_ptr() as *mut Sorted__lambda_at_lambda_decltype_type_cpp_22_18__);
        let mut i: i32 = (*this).size;
        'loop_: while ((i) > (0))
            && ({
                let _b: i32 = (*this).items[((i) - (1)) as usize];
                (*this).cmp.call(v, _b)
            })
        {
            (*this).items[(i) as usize] = (*this).items[((i) - (1)) as usize];
            i.postfix_dec();
        }
        (*this).items[(i) as usize] = v;
        (*this).size.postfix_inc();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).items).write([0_i32; 4]);
        (&raw mut (*this).size).write(0);
        (&raw mut (*this).cmp).write(FnPtr::<fn(i32, i32) -> bool>::new(
            |mut a: i32, mut b: i32| -> bool {
                unsafe {
                    return ((a) > (b));
                }
            },
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Sorted__lambda_at_lambda_decltype_type_cpp_19_23__ {
    pub items: [i32; 4],
    pub size: i32,
    pub cmp: FnPtr<fn(i32, i32) -> bool>,
}
impl Sorted__lambda_at_lambda_decltype_type_cpp_19_23__ {
    pub unsafe fn insert(
        this: LvalueRef<Sorted__lambda_at_lambda_decltype_type_cpp_19_23__>,
        mut v: i32,
    ) {
        let this = (this.as_ptr() as *mut Sorted__lambda_at_lambda_decltype_type_cpp_19_23__);
        let mut i: i32 = (*this).size;
        'loop_: while ((i) > (0))
            && ({
                let _b: i32 = (*this).items[((i) - (1)) as usize];
                (*this).cmp.call(v, _b)
            })
        {
            (*this).items[(i) as usize] = (*this).items[((i) - (1)) as usize];
            i.postfix_dec();
        }
        (*this).items[(i) as usize] = v;
        (*this).size.postfix_inc();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).items).write([0_i32; 4]);
        (&raw mut (*this).size).write(0);
        (&raw mut (*this).cmp).write(FnPtr::<fn(i32, i32) -> bool>::new(
            |mut a: i32, mut b: i32| -> bool {
                unsafe {
                    return ((a) < (b));
                }
            },
        ));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut greater: FnPtr<fn(i32, i32) -> bool> =
        FnPtr::<fn(i32, i32) -> bool>::new(|mut a: i32, mut b: i32| -> bool {
            unsafe {
                return ((a) > (b));
            }
        });
    object!(
        desc,
        Sorted__lambda_at_lambda_decltype_type_cpp_22_18__::constructor_1()
    );
    Sorted__lambda_at_lambda_decltype_type_cpp_22_18__::insert(LvalueRef::bind(&raw mut desc), 2);
    Sorted__lambda_at_lambda_decltype_type_cpp_22_18__::insert(LvalueRef::bind(&raw mut desc), 7);
    Sorted__lambda_at_lambda_decltype_type_cpp_22_18__::insert(LvalueRef::bind(&raw mut desc), 4);
    assert!(((desc.items[(0) as usize]) == (7)));
    assert!(((desc.items[(1) as usize]) == (4)));
    assert!(((desc.items[(2) as usize]) == (2)));
    object!(
        asc,
        Sorted__lambda_at_lambda_decltype_type_cpp_19_23__::constructor_1()
    );
    Sorted__lambda_at_lambda_decltype_type_cpp_19_23__::insert(LvalueRef::bind(&raw mut asc), 2);
    Sorted__lambda_at_lambda_decltype_type_cpp_19_23__::insert(LvalueRef::bind(&raw mut asc), 7);
    Sorted__lambda_at_lambda_decltype_type_cpp_19_23__::insert(LvalueRef::bind(&raw mut asc), 4);
    assert!(((asc.items[(0) as usize]) == (2)));
    assert!(((asc.items[(1) as usize]) == (4)));
    assert!(((asc.items[(2) as usize]) == (7)));
    let mut fresh: FnPtr<fn(i32, i32) -> bool> =
        FnPtr::<fn(i32, i32) -> bool>::new(|mut a: i32, mut b: i32| -> bool {
            unsafe {
                return ((a) > (b));
            }
        });
    assert!((fresh.call(3, 1,) as bool));
    assert!(!(fresh.call(1, 3,)));
    let mut assigned: FnPtr<fn(i32, i32) -> bool> =
        FnPtr::<fn(i32, i32) -> bool>::new(|mut a: i32, mut b: i32| -> bool {
            unsafe {
                return ((a) > (b));
            }
        });
    assigned = (greater).clone();
    assert!((assigned.call(5, 4,) as bool));
    let mut less: FnPtr<fn(i32, i32) -> bool> =
        FnPtr::<fn(i32, i32) -> bool>::new(|mut a: i32, mut b: i32| -> bool {
            unsafe {
                return ((a) < (b));
            }
        });
    assert!((less.call(1, 3,) as bool));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
