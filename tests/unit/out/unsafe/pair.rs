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
    let mut p1: (f64, i32) = ((1 as f64), 2);
    assert!(((p1.0) == (1_f64)));
    assert!(((p1.1) == (2)));
    let mut p2: (f64, i32) = ((3 as f64), 4);
    assert!(((p2.0) == (3_f64)));
    assert!(((p2.1) == (4)));
    let mut p3: (f64, i32) = match ((&mut { (5, 6) } as *mut (i32, i32)),) {
        (__tmp_0,) => {
            object!(__first, f64, |__this| ConstructibleFrom::construct(
                __this,
                (RvalueRef::<i32>::bind(&raw mut (*__tmp_0).0),)
            ));
            object!(__second, i32, |__this| ConstructibleFrom::construct(
                __this,
                (RvalueRef::<i32>::bind(&raw mut (*__tmp_0).1),)
            ));
            (
                move_constructed(&raw mut __first),
                move_constructed(&raw mut __second),
            )
        }
    };
    assert!(((p3.0) == (5_f64)));
    assert!(((p3.1) == (6)));
    let arr: [i32; 2] = [1, 2];
    let mut n: u32 = 2_u32;
    let mut const_ptr_pairs: UnsafeCxxVector<
        (*const i32, u64),
        UnsafeCxxStdAllocator<(*const i32, u64)>,
    > = {
        let mut __v: UnsafeCxxVector<(*const i32, u64), UnsafeCxxStdAllocator<(*const i32, u64)>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (1_usize,));
        __v
    };
    match (
        (&mut *UnsafeCxxVector::element(
            (&mut const_ptr_pairs
                as LvalueRef<
                    UnsafeCxxVector<(*const i32, u64), UnsafeCxxStdAllocator<(*const i32, u64)>>,
                >)
                .bind(),
            0_usize,
        ) as *mut (*const i32, u64)),
        (&mut { (arr.as_ptr().offset((1) as isize), n) } as *mut (*const i32, u32)),
    ) {
        (__tmp_1, __tmp_2) => {
            object!(__first, *const i32, |__this| ConvertibleTo::convert(
                RvalueRef::<*const i32>::bind(&raw mut (*__tmp_2).0),
                __this
            ));
            object!(__second, u64, |__this| ConvertibleTo::convert(
                RvalueRef::<u32>::bind(&raw mut (*__tmp_2).1),
                __this
            ));
            MoveAssignable::move_assign(&raw mut (*__tmp_1).0, (&raw mut __first).bind());
            MoveAssignable::move_assign(&raw mut (*__tmp_1).1, (&raw mut __second).bind());
        }
    };
    assert!(
        ((**UnsafeCxxVector::element(
            (&mut const_ptr_pairs
                as LvalueRef<
                    UnsafeCxxVector<(*const i32, u64), UnsafeCxxStdAllocator<(*const i32, u64)>>,
                >)
                .bind(),
            0_usize
        )
        .0) == (2))
            && ((*UnsafeCxxVector::element(
                (&mut const_ptr_pairs
                    as LvalueRef<
                        UnsafeCxxVector<
                            (*const i32, u64),
                            UnsafeCxxStdAllocator<(*const i32, u64)>,
                        >,
                    >)
                    .bind(),
                0_usize
            )
            .1) == (2_u64))
    );
    let mut p: (i32, i32) = (1, 2);
    let mut q: (i32, i32) = (3, 4);
    let mut f: *mut i32 = (&mut p.0 as *mut i32);
    {
        assign!(p.0 = (*&mut q).0);
        assign!(p.1 = (*&mut q).1);
    };
    assert!(((*f) == (3)));
    let alias: *mut (i32, i32) = &mut p;
    {
        assign!(p.0 = (*alias).0);
        assign!(p.1 = (*alias).1);
    };
    assert!(((*f) == (3)));
    let mut a: (i32, i32) = (1, 2);
    let mut pa: *mut i32 = (&mut a.0 as *mut i32);
    let mut b: (i32, i32) = a.clone();
    (*pa) = 9;
    assert!(((b.0) == (1)));
    assert!(((a.0) == (9)));
    let mut d: (i32, i32) = (1, 2);
    let mut s: (i32, i32) = (3, 4);
    let mut pd: *mut i32 = (&mut d.0 as *mut i32);
    let mut ps: *mut i32 = (&mut s.0 as *mut i32);
    {
        assign!(d.0 = RvalueRef(s.0));
        assign!(d.1 = RvalueRef(s.1));
    };
    assert!(((*pd) == (3)));
    (*ps) = 5;
    assert!(((d.0) == (3)));
    assert!(((s.0) == (5)));
    let mut w: (i64, i64) = ((1 as i64), (2 as i64));
    let mut narrow: (i32, i32) = (3, 4);
    let mut pw: *mut i64 = (&mut w.0 as *mut i64);
    {
        object!(__first, i64, |__this| ConvertibleTo::convert(
            LvalueRef::<Const<i32>>::bind(&raw const narrow.0),
            __this
        ));
        object!(__second, i64, |__this| ConvertibleTo::convert(
            LvalueRef::<Const<i32>>::bind(&raw const narrow.1),
            __this
        ));
        MoveAssignable::move_assign(&raw mut w.0, (&raw mut __first).bind());
        MoveAssignable::move_assign(&raw mut w.1, (&raw mut __second).bind());
    };
    assert!(((*pw) == (3_i64)));
    let mut m: (i32, i32) = (5, 6);
    {
        object!(__first, i64, |__this| ConvertibleTo::convert(
            RvalueRef::<i32>::bind(&raw mut m.0),
            __this
        ));
        object!(__second, i64, |__this| ConvertibleTo::convert(
            RvalueRef::<i32>::bind(&raw mut m.1),
            __this
        ));
        MoveAssignable::move_assign(&raw mut w.0, (&raw mut __first).bind());
        MoveAssignable::move_assign(&raw mut w.1, (&raw mut __second).bind());
    };
    assert!(((*pw) == (5_i64)));
    (*{
        assign!(p.0 = (*&mut q).0);
        assign!(p.1 = (*&mut q).1);
        &mut p
    })
    .1 = 7;
    assert!(((p.1) == (7)) && ((q.1) == (4)));
    (*{
        assign!(d.0 = RvalueRef(q.0));
        assign!(d.1 = RvalueRef(q.1));
        &mut d
    })
    .0 = 8;
    assert!(((d.0) == (8)) && ((d.1) == (4)));
    (*{
        object!(__first, i64, |__this| ConvertibleTo::convert(
            LvalueRef::<Const<i32>>::bind(&raw const narrow.0),
            __this
        ));
        object!(__second, i64, |__this| ConvertibleTo::convert(
            LvalueRef::<Const<i32>>::bind(&raw const narrow.1),
            __this
        ));
        MoveAssignable::move_assign(&raw mut w.0, (&raw mut __first).bind());
        MoveAssignable::move_assign(&raw mut w.1, (&raw mut __second).bind());
        &mut w
    })
    .1 = 9_i64;
    assert!(((w.0) == (3_i64)) && ((w.1) == (9_i64)));
    (*{
        object!(__first, i64, |__this| ConvertibleTo::convert(
            RvalueRef::<i32>::bind(&raw mut narrow.0),
            __this
        ));
        object!(__second, i64, |__this| ConvertibleTo::convert(
            RvalueRef::<i32>::bind(&raw mut narrow.1),
            __this
        ));
        MoveAssignable::move_assign(&raw mut w.0, (&raw mut __first).bind());
        MoveAssignable::move_assign(&raw mut w.1, (&raw mut __second).bind());
        &mut w
    })
    .0 = 10_i64;
    assert!(((*pw) == (10_i64)) && ((w.1) == (4_i64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
