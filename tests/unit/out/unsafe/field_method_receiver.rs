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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Counter {
    pub n: i32,
}
impl Counter {
    pub unsafe fn get(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn add(this: *mut Self, mut k: i32) {
        (*this).n += k;
    }
    pub unsafe fn self_(this: *mut Self) -> *mut Counter {
        return this;
    }
    pub unsafe fn take(this: *mut Self, mut other: *mut Counter) {
        (*this).n += (*other).n;
        (*other).n = 0;
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct S {
    pub tag: i32,
    pub c: Counter,
    pub arr: [Counter; 2],
    pub v: Vec<i32>,
}
impl S {
    pub unsafe fn bump(this: *mut Self) {
        (unsafe {
            let _k: i32 = (*this).tag;
            Counter::add(&raw mut (*this).c, _k)
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        unsafe {
            S {
                tag: 0_i32,
                c: <Counter>::default(),
                arr: [<Counter>::default(); 2],
                v: Vec::new(),
            }
        }
    }
}
pub unsafe fn run_0(mut o: *mut S) {
    (unsafe { Counter::add(&raw mut (*o).c, 2) });
    assert!(((unsafe { Counter::get(&raw const (*o).c,) }) == (2)));
    (unsafe { Counter::add(&raw mut (*o).arr[(1) as usize], 5) });
    assert!(((unsafe { Counter::get(&raw const (*o).arr[(1) as usize],) }) == (5)));
    (unsafe { Counter::add(&raw mut (*(unsafe { Counter::self_(&raw mut (*o).c) })), 1) });
    assert!(((unsafe { Counter::get(&raw const (*o).c,) }) == (3)));
    assert!(((unsafe { Counter::self_(&raw mut (*o).c,) }) == (&mut (*o).c as *mut Counter)));
    (unsafe {
        let _other: *mut Counter = (&mut (*o).arr[(1) as usize] as *mut Counter);
        Counter::take(&raw mut (*o).arr[(0) as usize], _other)
    });
    assert!(
        ((unsafe { Counter::get(&raw const (*o).arr[(0) as usize],) }) == (5))
            && ((unsafe { Counter::get(&raw const (*o).arr[(1) as usize],) }) == (0))
    );
    (unsafe {
        let _other: *mut Counter = (&mut (*o).c as *mut Counter);
        Counter::take(&raw mut (*o).c, _other)
    });
    assert!(((unsafe { Counter::get(&raw const (*o).c,) }) == (0)));
    (unsafe { S::bump(&raw mut (*o)) });
    assert!(((unsafe { Counter::get(&raw const (*o).c,) }) == (1)));
    match ((&mut (unsafe { Counter::get(&raw const (*o).c) }) as *mut i32),) {
        (__tmp_0,) => (*o).v.push_moved(__tmp_0),
    };
    assert!((((*o).v.len()) == (1_usize)) && (((&mut (*o)).v[(0_usize)]) == (1)));
    assert!((((*o).tag) == (1)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut local: S = S {
        tag: 0_i32,
        c: <Counter>::default(),
        arr: [<Counter>::default(); 2],
        v: Vec::new(),
    };
    local.tag = 1;
    (unsafe { run_0((&mut local as *mut S)) });
    let mut heap: *mut S = (Box::leak(Box::new(S {
        tag: 0_i32,
        c: <Counter>::default(),
        arr: [<Counter>::default(); 2],
        v: Vec::new(),
    })) as *mut S);
    (*heap).tag = 1;
    (unsafe { run_0(heap) });
    {
        let __p = heap;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
