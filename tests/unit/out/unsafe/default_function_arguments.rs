#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(mut a: i32, mut b: i32) -> i32 {
    return ((a) + (b));
}
pub unsafe fn baz_1(mut a: *mut i32, mut b: *mut i32) -> bool {
    return ((a) == (b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct Bar {
    pub v: i32,
}
impl Bar {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
impl Constructor<()> for Bar {
    unsafe fn constructor(this: *mut Self, _: ()) {
        Bar::constructor_1(this, 1);
    }
}
pub static mut counter_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut counter_2))
        });
        __static
    }
});
pub unsafe fn next_3() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)).prefix_inc());
}
pub unsafe fn lazy_4(mut x: i32) -> i32 {
    return x;
}
pub unsafe fn by_ref_5(b: *const Bar) -> i32 {
    return (*b).v;
}
pub static mut global_bar_6: std::cell::LazyCell<Bar> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: Bar = ZeroInitialization::zero_init();
            Bar::constructor_1(&raw mut __v, 9);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut global_bar_6))
        });
        __static
    }
});
pub unsafe fn by_global_ref_7(b: *const Bar) -> i32 {
    return (*b).v;
}
pub unsafe fn shifted_8(mut x: i32, mut y: i32) -> i32 {
    return ((x) + (y));
}
pub unsafe fn first_9(r: *mut [i32; 3]) -> i32 {
    return (*r)[(0) as usize];
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct Holder_int_ {
    pub v: i32,
}
impl Holder_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((foo_0(1, 10,)) == (11)));
    assert!(((foo_0(1, 2,)) == (3)));
    let mut a: i32 = 0;
    assert!(((baz_1((&mut a as *mut i32), std::ptr::null_mut(),) as i32) == (false as i32)));
    assert!(
        ((({
            let _a: *mut i32 = (&mut a as *mut i32);
            let _b: *mut i32 = (&mut a as *mut i32);
            baz_1(_a, _b)
        }) as i32)
            == (true as i32))
    );
    object!(b, Bar::constructor_1(1));
    assert!(((b.v) == (1)));
    {
        temporary!(__tmp_0: Bar  = ZeroInitialization::zero_init());
        assert!(
            (((*{
                temporary!(__tmp_0, Bar::constructor_1(&raw mut __tmp_0, 2));
                &mut __tmp_0
            })
            .v) == (2))
        )
    };
    let mut arr: [Bar; 3] = ZeroInitialization::zero_init();
    {
        for __tmp_1 in 0..3 {
            Bar::constructor_1(&raw mut (*&raw mut arr)[__tmp_1], 1);
        }
    };
    assert!(((arr[(0) as usize].v) == (1)));
    assert!(((arr[(2) as usize].v) == (1)));
    assert!(((lazy_4(5,)) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) == (0)));
    assert!(((lazy_4(next_3(),)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) == (1)));
    {
        temporary!(__tmp_2: Bar  = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_2, Bar::constructor_1(&raw mut __tmp_2, 7));
                by_ref_5(&mut __tmp_2)
            }) == (7))
        )
    };
    {
        temporary!(__tmp_3: Bar  = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_3, Bar::constructor_1(&raw mut __tmp_3, 3));
                by_ref_5(&mut __tmp_3)
            }) == (3))
        )
    };
    assert!(
        ((by_global_ref_7(&(*std::cell::LazyCell::force_mut(&mut *&raw mut global_bar_6)),))
            == (9))
    );
    {
        temporary!(__tmp_4: Bar  = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_4, Bar::constructor_1(&raw mut __tmp_4, 4));
                by_global_ref_7(&mut __tmp_4)
            }) == (4))
        )
    };
    object!(h, Holder_int_::constructor_1(4));
    assert!(((h.v) == (4)));
    assert!(((shifted_8(3, -1_i32,)) == (2)));
    assert!(((shifted_8(3, 4,)) == (7)));
    {
        temporary!(__tmp_5: [ i32 ; 3] );
        assert!(
            (({
                temporary!(__tmp_5 = [4, 5, 6,]);
                first_9(&mut __tmp_5)
            }) == (4))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const counter_2);
    std::cell::LazyCell::force(&*&raw const global_bar_6);
}
