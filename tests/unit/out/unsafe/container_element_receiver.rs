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
        let mut it: RandomAccessIterator<i32> = CxxVector::begin_const((v).bind_lvalue_const());
        'loop_: while {
            temporary!(__tmp_0: RandomAccessIterator<i32> );
            NotEqualComparable::is_not_equal(
                (&mut it).bind_lvalue_const(),
                ({
                    temporary!(__tmp_0 = CxxVector::end_const((v).bind_lvalue_const()));
                    &mut __tmp_0
                })
                .bind_lvalue_const(),
            )
        } {
            'for_body: {
                total += (*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr());
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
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
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_2: [ i32 ; 3] );
        temporary!(__tmp_1: CxxInitializerList<i32> );
        Constructor::constructor(
            (v),
            (({
                temporary!(
                    __tmp_1 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_2 = [1, 2, 3,]);
                            &mut __tmp_2
                        } as *const i32),
                        3
                    )
                );
                &mut __tmp_1
            })
            .bind_parameter_object(),),
        )
    });
    object!(h, Holder, |h| {
        temporary!(__tmp_4: [ i32 ; 2] );
        temporary!(__tmp_3: CxxInitializerList<i32> );
        {
            (&raw mut (*h).ref_).write(&mut v);
            Constructor::constructor(
                (&raw mut (*h).vec_),
                (({
                    temporary!(
                        __tmp_3 = CxxInitializerList::new(
                            ({
                                temporary!(__tmp_4 = [4, 5,]);
                                &mut __tmp_4
                            } as *const i32),
                            2
                        )
                    );
                    &mut __tmp_3
                })
                .bind_parameter_object(),),
            );
        }
    });
    assert!(((*CxxVector::data(((*&mut h).ref_).bind_lvalue())) == (1)));
    (*CxxVector::front(((*&mut h).ref_).bind_lvalue())) = 9;
    assert!(((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (9)));
    (*CxxVector::front(((*&mut h).ref_).bind_lvalue())) = 1;
    assert!(((*CxxVector::back((&mut (*&mut h).vec_).bind_lvalue())) == (5)));
    let mut p: *mut CxxVector<i32> = (&mut h.vec_ as *mut CxxVector<i32>);
    assert!(((*CxxVector::data((p).bind_lvalue())) == (4)));
    (*CxxVector::front((pick_0(&mut v, &mut h.vec_, false)).bind_lvalue())) = 7;
    assert!(((*CxxVector::element((&mut (*&mut h).vec_).bind_lvalue(), 0_usize)) == (7)));
    let mut m: Map<i32, (i32, CxxVector<i32>)> = Map::new();
    {
        temporary!(__tmp_5: i32 );
        temporary!(__tmp_6: i32 );
        CxxVector::push_back_rvalue(
            (&mut (*m.subscript_move(
                {
                    temporary!(__tmp_5 = 1);
                    &mut __tmp_5
                },
                || ZeroInitialization::zero_init(),
            )))
                .bind_lvalue(),
            ({
                temporary!(__tmp_6 = 8);
                &mut __tmp_6
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_8: i32 );
        temporary!(__tmp_7: RandomAccessIterator<i32> );
        assert!(
            ((*Indirection::indirection(
                ({
                    temporary!(
                        __tmp_7 = CxxVector::begin(
                            (&mut (*m.subscript_move(
                                {
                                    temporary!(__tmp_8 = 1);
                                    &mut __tmp_8
                                },
                                || ZeroInitialization::zero_init()
                            )))
                                .bind_lvalue()
                        )
                    );
                    &mut __tmp_7
                })
                .bind_lvalue_const()
            )
            .as_ptr())
                == (8))
        )
    };
    let c: *const CxxVector<i32> = &v;
    assert!(((*CxxVector::at_const((c).bind_lvalue_const(), 2_usize)) == (3)));
    assert!(((sum_1(&v,)) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
