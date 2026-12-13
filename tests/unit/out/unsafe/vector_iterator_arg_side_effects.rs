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
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4,]) as *const i32), 4)))
                .bind_parameter_object(),
        )
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it)
        .write(CxxVector::begin((&mut v).bind_lvalue())));
    {
        let mut __r: <RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult =
            ZeroInitialization::zero_init();
        PrefixIncrement::prefix_increment(&raw mut __r, (&mut it).bind_lvalue());
        __r.as_ptr()
    };
    object!(r, (RandomAccessIterator<i32>), |r| {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        (r).write(CxxVector::erase(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_0,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_0),
                    (temporary!(
                        __tmp_1,
                        PostfixIncrement::postfix_increment(
                            (&raw mut __tmp_1),
                            (&mut it).bind_lvalue()
                        )
                    ))
                    .bind_lvalue_const()
                )
            ))
            .bind_parameter_object(),
        ))
    });
    assert!(
        ((*(({
            let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut r).bind_lvalue_const());
            __r
        })
        .as_ptr() as *mut i32))
            == (3))
    );
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize)));
    object!(it2, (RandomAccessIterator<i32>), |it2| (it2)
        .write(CxxVector::begin((&mut v).bind_lvalue())));
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        &mut *MoveAssignable::move_assign(
            (&mut r).bind_lvalue().as_ptr(),
            (temporary!(
                __tmp_2,
                (&raw mut __tmp_2).write(CxxVector::insert_rvalue(
                    (&mut v).bind_lvalue(),
                    (temporary!(
                        __tmp_3,
                        CopyConstructible::copy_constructor(
                            (&raw mut __tmp_3),
                            (temporary!(
                                __tmp_4,
                                PostfixIncrement::postfix_increment(
                                    (&raw mut __tmp_4),
                                    (&mut it2).bind_lvalue()
                                )
                            ))
                            .bind_lvalue_const()
                        )
                    ))
                    .bind_parameter_object(),
                    (&mut (9)).bind_rvalue()
                ))
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        (((*(({
            let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut r).bind_lvalue_const());
            __r
        })
        .as_ptr() as *mut i32))
            == (9))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (9)))
            && ((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
    );
    let c: *const CxxVector<i32> = &v;
    let mut i: i32 = 1;
    assert!(
        ((*CxxVector::at_const((c).bind_lvalue_const(), (i.postfix_inc() as usize))) == (1))
            && ((i) == (2))
    );
    object!(w, (CxxVector<i32>), |w| Constructor::constructor(
        (w),
        (
            (&mut (CxxInitializerList::new((&mut ([10, 20, 30, 40,]) as *const i32), 4)))
                .bind_parameter_object(),
        )
    ));
    object!(a, (RandomAccessIterator<i32>), |a| (a)
        .write(CxxVector::end((&mut w).bind_lvalue())));
    let ra: *mut RandomAccessIterator<i32> = &mut (*{
        let mut __r: <RandomAccessIterator<i32>  as SubtractionAssignment<isize>>::SubtractionAssignmentResult = ZeroInitialization::zero_init();
        SubtractionAssignment::subtraction_assignment(
            &raw mut __r,
            (&mut a).bind_lvalue(),
            (&3_isize).bind_lvalue_const(),
        );
        __r.as_ptr()
    });
    assert!(
        ((ra) == (&mut a as *mut RandomAccessIterator<i32>))
            && ((*(({
                let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (&mut a).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut i32))
                == (20))
    );
    let rb: *mut RandomAccessIterator<i32> = &mut (*{
        let mut __r: <RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult =
            ZeroInitialization::zero_init();
        PrefixIncrement::prefix_increment(&raw mut __r, (&mut a).bind_lvalue());
        __r.as_ptr()
    });
    assert!(
        ((rb) == (&mut a as *mut RandomAccessIterator<i32>))
            && ((*(({
                let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (&mut a).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut i32))
                == (30))
    );
    let rc: *mut RandomAccessIterator<i32> = &mut (*{
        let mut __r: <RandomAccessIterator<i32> as PrefixDecrement>::PrefixDecrementResult =
            ZeroInitialization::zero_init();
        PrefixDecrement::prefix_decrement(&raw mut __r, (&mut a).bind_lvalue());
        __r.as_ptr()
    });
    assert!(
        ((rc) == (&mut a as *mut RandomAccessIterator<i32>))
            && ((*(({
                let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (&mut a).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut i32))
                == (20))
    );
    let rd: *mut RandomAccessIterator<i32> = &mut (*{
        let mut __r: <RandomAccessIterator<i32>  as AdditionAssignment<isize>>::AdditionAssignmentResult = ZeroInitialization::zero_init();
        AdditionAssignment::addition_assignment(
            &raw mut __r,
            (&mut a).bind_lvalue(),
            (&2_isize).bind_lvalue_const(),
        );
        __r.as_ptr()
    });
    assert!(
        ((rd) == (&mut a as *mut RandomAccessIterator<i32>))
            && ((*(({
                let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (&mut a).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut i32))
                == (40))
    );
    object!(b, (RandomAccessIterator<i32>), |b| (b)
        .write(CxxVector::begin((&mut w).bind_lvalue())));
    let mut x: i32 = (*(({
        let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
            ZeroInitialization::zero_init();
        Indirection::indirection(
            &raw mut __r,
            ({
                let mut __r: <RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult =
                    ZeroInitialization::zero_init();
                PrefixIncrement::prefix_increment(&raw mut __r, (&mut b).bind_lvalue());
                __r.as_ptr()
            })
            .bind_lvalue_const(),
        );
        __r
    })
    .as_ptr() as *mut i32));
    assert!(((x) == (20)));
    object!(k, (RandomAccessIterator<i32>), |k| {
        CopyConstructible::copy_constructor(
            (k),
            ({
                let mut __r: <RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult =
                    ZeroInitialization::zero_init();
                PrefixIncrement::prefix_increment(&raw mut __r, (&mut b).bind_lvalue());
                __r.as_ptr()
            })
            .bind_lvalue_const(),
        )
    });
    {
        let mut __r: <RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult =
            ZeroInitialization::zero_init();
        PrefixIncrement::prefix_increment(&raw mut __r, (&mut k).bind_lvalue());
        __r.as_ptr()
    };
    assert!(
        ((*(({
            let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut k).bind_lvalue_const());
            __r
        })
        .as_ptr() as *mut i32))
            == (40))
            && ((*(({
                let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (&mut b).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut i32))
                == (30))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
