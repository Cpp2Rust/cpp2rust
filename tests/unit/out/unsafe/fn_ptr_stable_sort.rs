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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Item {
    pub key: i32,
    pub value: i32,
}
pub unsafe fn Compare_0(a: *const Item, b: *const Item) -> bool {
    return (((*a).key) < ((*b).key));
}
pub unsafe fn CompareDesc_1(a: *const Item, b: *const Item) -> bool {
    return (((*a).key) > ((*b).key));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>> = {
        let mut __v: UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
        (&mut { Item { key: 3, value: 30 } }).bind::<RvalueRef<Item>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
        (&mut { Item { key: 1, value: 10 } }).bind::<RvalueRef<Item>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
        (&mut { Item { key: 2, value: 20 } }).bind::<RvalueRef<Item>>(),
    );
    {
        let mut __tmp_3 = {
            UnsafeCxxVector::begin(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
            )
        };
        let __n = UnsafeCxxVector::end(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
        )
        .iter_distance(&__tmp_3);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_3.iter_at(__x) as *const _;
            let __b = __tmp_3.iter_at(__y) as *const _;
            if (Compare_0 as unsafe fn(*const Item, *const Item) -> bool).call(__a, __b) {
                std::cmp::Ordering::Less
            } else if (Compare_0 as unsafe fn(*const Item, *const Item) -> bool).call(__b, __a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_3.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_3.iter_at(__i), __v);
        }
    };
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
            0_usize
        ))
        .key)
            == (1))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
            1_usize
        ))
        .key)
            == (2))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
            2_usize
        ))
        .key)
            == (3))
    );
    {
        let mut __tmp_4 = {
            UnsafeCxxVector::begin(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
            )
        };
        let __n = UnsafeCxxVector::end(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
        )
        .iter_distance(&__tmp_4);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_4.iter_at(__x) as *const _;
            let __b = __tmp_4.iter_at(__y) as *const _;
            if (CompareDesc_1 as unsafe fn(*const Item, *const Item) -> bool).call(__a, __b) {
                std::cmp::Ordering::Less
            } else if (CompareDesc_1 as unsafe fn(*const Item, *const Item) -> bool).call(__b, __a)
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_4.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_4.iter_at(__i), __v);
        }
    };
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
            0_usize
        ))
        .key)
            == (3))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
            1_usize
        ))
        .key)
            == (2))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
            2_usize
        ))
        .key)
            == (1))
    );
    assert!(
        ({
            let _a: *const Item = &(*UnsafeCxxVector::element(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
                2_usize,
            ));
            let _b: *const Item = &(*UnsafeCxxVector::element(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<Item, UnsafeCxxStdAllocator<Item>>>>(),
                0_usize,
            ));
            (Compare_0)(_a, _b)
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
