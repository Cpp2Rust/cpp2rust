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
    (*(*v).element((0_usize))) += x;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut next_0)).postfix_inc();
}
pub unsafe fn push_and_size_2(v: LvalueRef<CxxVector<i32>>) -> i32 {
    let v = (v.as_ptr() as *mut CxxVector<i32>);
    CxxVector::push_back((v).bind_lvalue(), (42));
    return (((*v).size()) as i32);
}
pub unsafe fn at_after_push_3(mut v: *mut CxxVector<i32>) -> i32 {
    return (*match ({ (((push_and_size_2(LvalueRef::bind(&mut (*v)))) - (1)) as usize) },) {
        (mut __tmp_0,) => &mut *(*v).at((__tmp_0)),
    });
}
pub unsafe fn conditional_receiver_4(mut first: bool) {
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b),
        (
            (&mut (CxxInitializerList::new((&mut ([4, 5,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    assert!(
        (((*if first {
            (&mut a as *mut CxxVector<i32>)
        } else {
            (&mut b as *mut CxxVector<i32>)
        })
        .size())
            == ((if first { 3 } else { 2 }) as usize))
    );
    (*(*if first {
        (&mut a as *mut CxxVector<i32>)
    } else {
        (&mut b as *mut CxxVector<i32>)
    })
    .at((0_usize)))
    .postfix_inc();
    (*(*if first {
        (&mut a as *mut CxxVector<i32>)
    } else {
        (&mut b as *mut CxxVector<i32>)
    })
    .back()) = 9;
    assert!(
        (((*(a).element((0_usize))) == (if first { 2 } else { 1 }))
            && ((*(b).element((1_usize))) == (if first { 5 } else { 9 })))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((4_usize), (&mut (1)).bind_lvalue_const())
    ));
    object!(items, (CxxVector<u32>), |items| Constructor::construct(
        (items),
        ((3_usize),)
    ));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((items).size())) {
            'for_body: {
                (*(items).element((i as usize))) = (i).wrapping_mul(2_u32);
            }
            i.prefix_inc();
        }
    }
    match ({ 5_u32 }, &mut (*(items).element((1_usize)))) {
        (__tmp_1, __tmp_2) => {
            (*__tmp_2) = (*__tmp_2).wrapping_add(__tmp_1);
        }
    };
    (*(items).element((2_usize))).postfix_inc();
    assert!(
        ((((*(items).element((0_usize))) == (0_u32))
            && ((*(items).element((1_usize))) == (7_u32)))
            && ((*(items).element((2_usize))) == (5_u32)))
    );
    (*match ({ ((*(v).element((0_usize))) as usize) },) {
        (mut __tmp_3,) => &mut *(v).element((__tmp_3)),
    }) = 3;
    (*match ({ ((*(v).element((1_usize))) as usize) },) {
        (mut __tmp_4,) => &mut *(v).element((__tmp_4)),
    }) = ((*(v).element((1_usize))) + (4));
    assert!((((*(v).element((1_usize))) == (3)) && ((*(v).element((3_usize))) == (7))));
    let mut p: *mut i32 = (&mut (*(v).element((0_usize))) as *mut i32);
    (*(v).element(((*p) as usize))) = 9;
    assert!(((*(v).element((1_usize))) == (9)));
    (*match ({ (bump_1((&mut v as *mut CxxVector<i32>), 10) as usize) },) {
        (mut __tmp_5,) => &mut *(v).element((__tmp_5)),
    }) = 2;
    assert!(((*(v).element((0_usize))) == (2)));
    assert!(
        ((({
            let _v: *mut CxxVector<i32> = (&mut v as *mut CxxVector<i32>);
            let _x: i32 = (*(v).element((2_usize)));
            bump_1(_v, _x)
        }) == (1))
            && ((*(v).element((0_usize))) == (3)))
    );
    object!(pushed, (CxxVector<i32>), |pushed| Constructor::construct(
        (pushed),
        ()
    ));
    assert!(((at_after_push_3((&mut pushed as *mut CxxVector<i32>),)) == (42)));
    assert!(
        (((*match ({ (((push_and_size_2(LvalueRef::bind(&mut pushed),)) - (2)) as usize) },) {
            (mut __tmp_6,) => {
                &mut *(pushed).at((__tmp_6))
            }
        }) == (42))
            && (((pushed).size()) == (2_usize)))
    );
    conditional_receiver_4(true);
    conditional_receiver_4(false);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const next_0);
}
