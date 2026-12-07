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
#[derive(
    Clone,
    VaArg,
    CppRecord,
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    CopyAssignable,
    MoveAssignable,
    Swappable,
)]
#[memberwise(move_constructor)]
#[derive(Conversions)]
#[conversions(copy, move)]
pub struct Holder {
    pub ref_: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    pub vec_: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
pub unsafe fn pick_0(
    a: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    b: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    mut first: bool,
) -> *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> {
    return if first { (a) } else { (b) };
}
pub unsafe fn sum_1(v: *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>) -> i32 {
    let mut total: i32 = 0;
    {
        let mut it: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin_const(
            (v as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind(),
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind(),
            (&mut {
                UnsafeCxxVector::end_const(
                    (v as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                        .bind(),
                )
            })
                .bind(),
        ) {
            'for_body: {
                total += (*it.iter_deref());
            }
            {
                it.iter_inc();
            };
        }
    }
    return ((total)
        + (*UnsafeCxxVector::at_const(
            (v as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind(),
            0_usize,
        )));
}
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
                (UnsafeCxxInitializerList::new([1, 2, 3]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    let mut h: Holder = Holder {
        ref_: &mut v,
        vec_: {
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(
                &raw mut __v,
                (ParameterObject::bind(
                    (UnsafeCxxInitializerList::new([4, 5]))
                        .bind()
                        .as_const_ptr()
                        .cast_mut(),
                ),),
            );
            __v
        },
    };
    assert!(
        ((*UnsafeCxxVector::data(
            (h.ref_ as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind()
        )) == (1))
    );
    *UnsafeCxxVector::front(
        (h.ref_ as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    ) = 9;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (9))
    );
    *UnsafeCxxVector::front(
        (h.ref_ as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    ) = 1;
    assert!(
        ((*UnsafeCxxVector::back(
            (&mut h.vec_ as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind()
        )) == (5))
    );
    let mut p: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
        (&mut h.vec_ as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>);
    assert!(
        ((*UnsafeCxxVector::data(
            (p as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind()
        )) == (4))
    );
    *UnsafeCxxVector::front(
        (pick_0(&mut v, &mut h.vec_, false)
            as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind(),
    ) = 7;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut h.vec_ as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (7))
    );
    let mut m: UnsafeMap<i32, (i32, UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>)> =
        UnsafeMap::new();
    {
        let mut __tmp_1: i32;
        UnsafeCxxVector::push_back(
            ({
                __tmp_1 = 1;
                &mut (*m.subscript_move(
                    &mut __tmp_1,
                    |__k| cpp_move!(__k),
                    || ZeroInitialization::zero_init(),
                ))
            } as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                .bind(),
            (&mut 8).bind(),
        )
    };
    {
        let mut __tmp_3: i32;
        assert!(
            ((*UnsafeCxxVector::begin(
                ({
                    __tmp_3 = 1;
                    &mut (*m.subscript_move(
                        &mut __tmp_3,
                        |__k| cpp_move!(__k),
                        || ZeroInitialization::zero_init(),
                    ))
                } as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                    .bind()
            )
            .iter_deref())
                == (8))
        )
    };
    let c: *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = &v;
    assert!(
        ((*UnsafeCxxVector::at_const(
            (c as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind(),
            2_usize
        )) == (3))
    );
    assert!(((sum_1(&v,)) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
