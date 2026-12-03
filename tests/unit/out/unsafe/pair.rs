extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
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
    let mut p3: (f64, i32) = match ((&mut (5, 6) as *mut (i32, i32)),) {
        (__tmp_0,) => {
            let mut __first = std::mem::MaybeUninit::<f64>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__first.as_mut_ptr(),
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).0),),
            );
            let mut __second = std::mem::MaybeUninit::<i32>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__second.as_mut_ptr(),
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).1),),
            );
            (__first.assume_init(), __second.assume_init())
        }
    };
    assert!(((p3.0) == (5_f64)));
    assert!(((p3.1) == (6)));
    let arr: [i32; 2] = [1, 2];
    let mut n: u32 = 2_u32;
    let mut const_ptr_pairs: Vec<(*const i32, u64)> =
        Vec::from_fn(1_usize, |_| (std::ptr::null(), 0_u64));
    match (
        (&mut const_ptr_pairs[(0_usize)] as *mut (*const i32, u64)),
        (&mut (arr.as_ptr().offset((1) as isize), n) as *mut (*const i32, u32)),
    ) {
        (__tmp_1, __tmp_2) => {
            let mut __first = std::mem::MaybeUninit::<*const i32>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__first.as_mut_ptr(),
                (RvalueRefUnsafe::<*const i32>::bind(&raw mut (*__tmp_2).0),),
            );
            let mut __second = std::mem::MaybeUninit::<u64>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__second.as_mut_ptr(),
                (RvalueRefUnsafe::<u32>::bind(&raw mut (*__tmp_2).1),),
            );
            MoveAssignableUnsafe::move_assign(
                &mut (*__tmp_1).0,
                RvalueRefUnsafe::<*const i32>::bind(__first.as_mut_ptr()),
            );
            MoveAssignableUnsafe::move_assign(
                &mut (*__tmp_1).1,
                RvalueRefUnsafe::<u64>::bind(__second.as_mut_ptr()),
            );
        }
    };
    assert!(
        ((*const_ptr_pairs[(0_usize)].0) == (2)) && ((const_ptr_pairs[(0_usize)].1) == (2_u64))
    );
    let mut p: (i32, i32) = (1, 2);
    let mut q: (i32, i32) = (3, 4);
    let mut f: *mut i32 = (&mut p.0 as *mut i32);
    {
        assign_unsafe!(p.0 = (*&mut q).0);
        assign_unsafe!(p.1 = (*&mut q).1);
    };
    assert!(((*f) == (3)));
    let alias: *mut (i32, i32) = &mut p;
    {
        assign_unsafe!(p.0 = (*alias).0);
        assign_unsafe!(p.1 = (*alias).1);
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
        assign_unsafe!(d.0 = RvalueRefUnsafe(s.0));
        assign_unsafe!(d.1 = RvalueRefUnsafe(s.1));
    };
    assert!(((*pd) == (3)));
    (*ps) = 5;
    assert!(((d.0) == (3)));
    assert!(((s.0) == (5)));
    let mut w: (i64, i64) = ((1 as i64), (2 as i64));
    let mut narrow: (i32, i32) = (3, 4);
    let mut pw: *mut i64 = (&mut w.0 as *mut i64);
    {
        let mut __first = std::mem::MaybeUninit::<i64>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__first.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const narrow.0),),
        );
        let mut __second = std::mem::MaybeUninit::<i64>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__second.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const narrow.1),),
        );
        MoveAssignableUnsafe::move_assign(
            &mut w.0,
            RvalueRefUnsafe::<i64>::bind(__first.as_mut_ptr()),
        );
        MoveAssignableUnsafe::move_assign(
            &mut w.1,
            RvalueRefUnsafe::<i64>::bind(__second.as_mut_ptr()),
        );
    };
    assert!(((*pw) == (3_i64)));
    let mut m: (i32, i32) = (5, 6);
    {
        let mut __first = std::mem::MaybeUninit::<i64>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__first.as_mut_ptr(),
            (RvalueRefUnsafe::<i32>::bind(&raw mut m.0),),
        );
        let mut __second = std::mem::MaybeUninit::<i64>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__second.as_mut_ptr(),
            (RvalueRefUnsafe::<i32>::bind(&raw mut m.1),),
        );
        MoveAssignableUnsafe::move_assign(
            &mut w.0,
            RvalueRefUnsafe::<i64>::bind(__first.as_mut_ptr()),
        );
        MoveAssignableUnsafe::move_assign(
            &mut w.1,
            RvalueRefUnsafe::<i64>::bind(__second.as_mut_ptr()),
        );
    };
    assert!(((*pw) == (5_i64)));
    (*{
        assign_unsafe!(p.0 = (*&mut q).0);
        assign_unsafe!(p.1 = (*&mut q).1);
        &mut p
    })
    .1 = 7;
    assert!(((p.1) == (7)) && ((q.1) == (4)));
    (*{
        assign_unsafe!(d.0 = RvalueRefUnsafe(q.0));
        assign_unsafe!(d.1 = RvalueRefUnsafe(q.1));
        &mut d
    })
    .0 = 8;
    assert!(((d.0) == (8)) && ((d.1) == (4)));
    (*{
        let mut __first = std::mem::MaybeUninit::<i64>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__first.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const narrow.0),),
        );
        let mut __second = std::mem::MaybeUninit::<i64>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__second.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const narrow.1),),
        );
        MoveAssignableUnsafe::move_assign(
            &mut w.0,
            RvalueRefUnsafe::<i64>::bind(__first.as_mut_ptr()),
        );
        MoveAssignableUnsafe::move_assign(
            &mut w.1,
            RvalueRefUnsafe::<i64>::bind(__second.as_mut_ptr()),
        );
        &mut w
    })
    .1 = 9_i64;
    assert!(((w.0) == (3_i64)) && ((w.1) == (9_i64)));
    (*{
        let mut __first = std::mem::MaybeUninit::<i64>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__first.as_mut_ptr(),
            (RvalueRefUnsafe::<i32>::bind(&raw mut narrow.0),),
        );
        let mut __second = std::mem::MaybeUninit::<i64>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__second.as_mut_ptr(),
            (RvalueRefUnsafe::<i32>::bind(&raw mut narrow.1),),
        );
        MoveAssignableUnsafe::move_assign(
            &mut w.0,
            RvalueRefUnsafe::<i64>::bind(__first.as_mut_ptr()),
        );
        MoveAssignableUnsafe::move_assign(
            &mut w.1,
            RvalueRefUnsafe::<i64>::bind(__second.as_mut_ptr()),
        );
        &mut w
    })
    .0 = 10_i64;
    assert!(((*pw) == (10_i64)) && ((w.1) == (4_i64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
