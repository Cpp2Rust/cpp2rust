#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut next_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn bump_1(mut v: *mut CxxVector<i32>, mut x: i32) -> i32 {
    (*((CxxVector::element((v).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr() as *mut i32)) += x;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut next_0)).postfix_inc();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        ((4_usize), (&mut (1)).bind_lvalue_const())
    ));
    object!(items, (CxxVector<u32>), |items| Constructor::constructor(
        (items),
        ((3_usize),)
    ));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut items).bind_lvalue_const()))) {
            'for_body: {
                (*((CxxVector::element((&mut items).bind_lvalue(), (i as usize)).bind_lvalue())
                    .as_ptr() as *mut u32)) = (i).wrapping_mul(2_u32);
            }
            i.prefix_inc();
        }
    }
    match (
        { 5_u32 },
        &mut (*((CxxVector::element((&mut items).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut u32)),
    ) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
        }
    };
    (*((CxxVector::element((&mut items).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
        as *mut u32))
        .postfix_inc();
    assert!(
        ((((*((CxxVector::element((&mut items).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut u32))
            == (0_u32))
            && ((*((CxxVector::element((&mut items).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_ptr() as *mut u32))
                == (7_u32)))
            && ((*((CxxVector::element((&mut items).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_ptr() as *mut u32))
                == (5_u32)))
    );
    (*((CxxVector::element(
        (&mut v).bind_lvalue(),
        ((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32)) as usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut i32)) = 3;
    (*((CxxVector::element(
        (&mut v).bind_lvalue(),
        ((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32)) as usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut i32)) = ((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))
        .bind_lvalue())
    .as_ptr() as *mut i32))
        + (4));
    assert!(
        (((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (3))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), (3_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (7)))
    );
    let mut p: *mut i32 = (&mut (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))
        .bind_lvalue())
    .as_ptr() as *mut i32)) as *mut i32);
    (*((CxxVector::element((&mut v).bind_lvalue(), ((*p) as usize)).bind_lvalue()).as_ptr()
        as *mut i32)) = 9;
    assert!(
        ((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (9))
    );
    (*((CxxVector::element(
        (&mut v).bind_lvalue(),
        (bump_1((&mut v as *mut CxxVector<i32>), 10) as usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut i32)) = 2;
    assert!(
        ((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (2))
    );
    assert!(
        ((({
            let _v: *mut CxxVector<i32> = (&mut v as *mut CxxVector<i32>);
            let _x: i32 = (*((CxxVector::element((&mut v).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_ptr() as *mut i32));
            bump_1(_v, _x)
        }) == (1))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (3)))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const next_0);
}
