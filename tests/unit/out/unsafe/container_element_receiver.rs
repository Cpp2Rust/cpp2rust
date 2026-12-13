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
pub struct Holder {
    pub ref_: *mut CxxVector<i32>,
    pub vec_: CxxVector<i32>,
}
pub unsafe fn pick_0(
    a: *mut CxxVector<i32>,
    b: *mut CxxVector<i32>,
    mut first: bool,
) -> *mut CxxVector<i32> {
    return if first { (a) } else { (b) };
}
pub unsafe fn sum_1(v: *const CxxVector<i32>) -> i32 {
    let mut total: i32 = 0;
    {
        object!(it, (RandomAccessIterator<i32>), |it| (it)
            .write(CxxVector::begin_const((v).bind_lvalue_const())));
        'loop_: while {
            temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            NotEqualComparable::is_not_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(
                    __tmp_0,
                    (&raw mut __tmp_0).write(CxxVector::end_const((v).bind_lvalue_const()))
                ))
                .bind_lvalue_const(),
            )
        } {
            'for_body: {
                total += (*(({
                    let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                        ZeroInitialization::zero_init();
                    Indirection::indirection(&raw mut __r, (&mut it).bind_lvalue_const());
                    __r
                })
                .as_ptr() as *const i32));
            }
            {
                let mut __r: <RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult =
                    ZeroInitialization::zero_init();
                PrefixIncrement::prefix_increment(&raw mut __r, (&mut it).bind_lvalue());
                __r.as_ptr()
            };
        }
    }
    return ((total) + (*CxxVector::at_const((v).bind_lvalue_const(), 0_usize)));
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
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(h, (Holder), |h| {
        (&raw mut (*h).ref_).write(&mut v);
        Constructor::constructor(
            (&raw mut (*h).vec_),
            (
                (&mut (CxxInitializerList::new((&mut ([4, 5]) as *const i32), 2)))
                    .bind_parameter_object(),
            ),
        );
    });
    assert!(((*CxxVector::data((h.ref_).bind_lvalue())) == (1)));
    (*CxxVector::front((h.ref_).bind_lvalue())) = 9;
    assert!(((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (9)));
    (*CxxVector::front((h.ref_).bind_lvalue())) = 1;
    assert!(((*CxxVector::back((&mut h.vec_).bind_lvalue())) == (5)));
    let mut p: *mut CxxVector<i32> = (&mut h.vec_ as *mut CxxVector<i32>);
    assert!(((*CxxVector::data((p).bind_lvalue())) == (4)));
    (*CxxVector::front((pick_0(&mut v, &mut h.vec_, false)).bind_lvalue())) = 7;
    assert!(((*CxxVector::element((&mut h.vec_).bind_lvalue(), 0_usize)) == (7)));
    let mut m: Map<i32, (i32, CxxVector<i32>)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe { Destructible::destroy(__p) });
    CxxVector::push_back_rvalue(
        (&mut (*m.subscript_move(&mut (1), || ZeroInitialization::zero_init()))).bind_lvalue(),
        (&mut (8)).bind_rvalue(),
    );
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            ((*(({
                let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(
                    &raw mut __r,
                    (temporary!(
                        __tmp_1,
                        (&raw mut __tmp_1).write(CxxVector::begin(
                            (&mut (*m
                                .subscript_move(&mut (1), || ZeroInitialization::zero_init())))
                                .bind_lvalue()
                        ))
                    ))
                    .bind_lvalue_const(),
                );
                __r
            })
            .as_ptr() as *mut i32))
                == (8))
        )
    };
    let c: *const CxxVector<i32> = &v;
    assert!(((*CxxVector::at_const((c).bind_lvalue_const(), 2_usize)) == (3)));
    assert!(((sum_1(&v,)) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
