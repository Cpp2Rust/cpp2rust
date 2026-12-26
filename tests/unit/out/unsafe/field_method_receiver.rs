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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counter {
    pub n: i32,
}
impl Counter {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Counter);
        return (*this).n;
    }
    pub unsafe fn add(this: LvalueRef<Self>, mut k: i32) {
        let this = (this.as_ptr() as *mut Counter);
        (*this).n += k;
    }
    pub unsafe fn self_(this: LvalueRef<Self>) -> *mut Counter {
        let this = (this.as_ptr() as *mut Counter);
        return this;
    }
    pub unsafe fn take(this: LvalueRef<Self>, mut other: *mut Counter) {
        let this = (this.as_ptr() as *mut Counter);
        (*this).n += (*other).n;
        (*other).n = 0;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct S {
    pub tag: i32,
    pub c: Counter,
    pub arr: [Counter; 2],
    pub v: CxxVector<i32>,
}
impl S {
    pub unsafe fn bump(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut S);
        ({
            let _k: i32 = (*this).tag;
            Counter::add(LvalueRef::bind(&raw mut (*this).c), _k)
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<S>) {
        let _a0 = (_a0.as_ptr() as *mut S);
        (&raw mut (*this).tag).write((*_a0).tag);
        (&raw mut (*this).c).write((*_a0).c);
        (&raw mut (*this).arr).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            (*_a0).arr[(__i)]
        }));
        Constructor::construct((&raw mut (*this).v), ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).tag).write(0_i32);
        (&raw mut (*this).c).write(<Counter>::default());
        (&raw mut (*this).arr).write([<Counter>::default(); 2]);
        Constructor::construct((&raw mut (*this).v), ());
    }
}
pub unsafe fn run_0(mut o: *mut S) {
    Counter::add(LvalueRef::bind(&raw mut (*o).c), 2);
    assert!(((Counter::get(LvalueRef::bind(&raw const (*o).c),)) == (2)));
    Counter::add(LvalueRef::bind(&raw mut (*o).arr[(1) as usize]), 5);
    assert!(((Counter::get(LvalueRef::bind(&raw const (*o).arr[(1) as usize]),)) == (5)));
    Counter::add(
        LvalueRef::bind(&raw mut (*Counter::self_(LvalueRef::bind(&raw mut (*o).c)))),
        1,
    );
    assert!(((Counter::get(LvalueRef::bind(&raw const (*o).c),)) == (3)));
    assert!(((Counter::self_(LvalueRef::bind(&raw mut (*o).c),)) == (&mut (*o).c as *mut Counter)));
    ({
        let _other: *mut Counter = (&mut (*o).arr[(1) as usize] as *mut Counter);
        Counter::take(LvalueRef::bind(&raw mut (*o).arr[(0) as usize]), _other)
    });
    assert!(
        (((Counter::get(LvalueRef::bind(&raw const (*o).arr[(0) as usize]),)) == (5))
            && ((Counter::get(LvalueRef::bind(&raw const (*o).arr[(1) as usize]),)) == (0)))
    );
    ({
        let _other: *mut Counter = (&mut (*o).c as *mut Counter);
        Counter::take(LvalueRef::bind(&raw mut (*o).c), _other)
    });
    assert!(((Counter::get(LvalueRef::bind(&raw const (*o).c),)) == (0)));
    S::bump(LvalueRef::bind(&raw mut (*o)));
    assert!(((Counter::get(LvalueRef::bind(&raw const (*o).c),)) == (1)));
    CxxVector::push_back_rvalue(
        (&mut (*o).v).bind_lvalue(),
        (&mut (Counter::get(LvalueRef::bind(&raw const (*o).c)))).bind_rvalue(),
    );
    assert!(
        (((CxxVector::size((&mut (*o).v).bind_lvalue_const())) == (1_usize))
            && ((CxxVector::element((&mut (*o).v).bind_lvalue(), (0_usize)).read()) == (1)))
    );
    assert!((((*o).tag) == (1)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(local, (S), |local| {
        (&raw mut (*local).tag).write(0_i32);
        (&raw mut (*local).c).write(<Counter>::default());
        (&raw mut (*local).arr).write([<Counter>::default(); 2]);
        Constructor::construct((&raw mut (*local).v), ());
    });
    local.tag = 1;
    run_0((&mut local as *mut S));
    let mut heap: *mut S = {
        let __p: *mut S = Box::leak(Box::new(<S>::zero_init()));
        {
            (&raw mut (*__p).tag).write(0_i32);
            (&raw mut (*__p).c).write(<Counter>::default());
            (&raw mut (*__p).arr).write([<Counter>::default(); 2]);
            Constructor::construct((&raw mut (*__p).v), ());
        };
        __p
    };
    (*heap).tag = 1;
    run_0(heap);
    {
        let __p = heap;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
