#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([1, 2, 3, 4]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    let mut it: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    {
        it.iter_inc();
    };
    let mut r: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::erase(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        <UnsafeRandomAccessIterator<i32>>::from(it.iter_post_inc()),
    );
    assert!(((*r.iter_deref()) == (3)));
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (3_usize))
    );
    let mut it2: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    {
        r = {
            let mut __tmp_0: i32 = 9;
            UnsafeCxxVector::insert(
                (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                <UnsafeRandomAccessIterator<i32>>::from(it2.iter_post_inc()),
                (&mut __tmp_0).bind(),
            )
        };
    };
    assert!(
        (((*r.iter_deref()) == (9))
            && ((*UnsafeCxxVector::element(
                (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                0_usize
            )) == (9)))
            && ((UnsafeCxxVector::size(
                (&mut v as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            )) == (4_usize))
    );
    let c: *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = &v;
    let mut i: i32 = 1;
    assert!(
        ((*UnsafeCxxVector::at_const(
            (c as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind(),
            (i.postfix_inc() as usize)
        )) == (1))
            && ((i) == (2))
    );
    let mut w: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([10, 20, 30, 40]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    let mut a: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::end(
        (&mut w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    let ra: *mut UnsafeRandomAccessIterator<i32> = &mut (*{
        a.iter_add_assign(-3_isize);
        &mut a
    });
    assert!(
        ((ra) == (&mut a as *mut UnsafeRandomAccessIterator<i32>)) && ((*a.iter_deref()) == (20))
    );
    let rb: *mut UnsafeRandomAccessIterator<i32> = &mut (*{
        a.iter_inc();
        &mut a
    });
    assert!(
        ((rb) == (&mut a as *mut UnsafeRandomAccessIterator<i32>)) && ((*a.iter_deref()) == (30))
    );
    let rc: *mut UnsafeRandomAccessIterator<i32> = &mut (*{
        a.iter_dec();
        &mut a
    });
    assert!(
        ((rc) == (&mut a as *mut UnsafeRandomAccessIterator<i32>)) && ((*a.iter_deref()) == (20))
    );
    let rd: *mut UnsafeRandomAccessIterator<i32> = &mut (*{
        a.iter_add_assign(2_isize);
        &mut a
    });
    assert!(
        ((rd) == (&mut a as *mut UnsafeRandomAccessIterator<i32>)) && ((*a.iter_deref()) == (40))
    );
    let mut b: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin(
        (&mut w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    let mut x: i32 = (*(*{
        b.iter_inc();
        &mut b
    })
    .iter_deref());
    assert!(((x) == (20)));
    let mut k: UnsafeRandomAccessIterator<i32> = (*{
        b.iter_inc();
        &mut b
    })
    .clone();
    {
        k.iter_inc();
    };
    assert!(((*k.iter_deref()) == (40)) && ((*b.iter_deref()) == (30)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
