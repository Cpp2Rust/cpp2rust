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
    a: LvalueRef<CxxVector<i32>>,
    b: LvalueRef<CxxVector<i32>>,
    mut first: bool,
) -> LvalueRef<CxxVector<i32>> {
    let a = (a.as_ptr() as *mut CxxVector<i32>);
    let b = (b.as_ptr() as *mut CxxVector<i32>);
    return LvalueRef::bind(if first { (a) } else { (b) });
}
pub unsafe fn sum_1(v: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let v = (v.as_ptr() as *const CxxVector<i32>);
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
                total += (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                    as *const i32));
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue());
        }
    }
    return ((total)
        + (*((CxxVector::at_const((v).bind_lvalue_const(), (0_usize)).bind_lvalue_const()).as_ptr()
            as *const i32)));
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
    (*((CxxVector::front((h.ref_).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)) = 9;
    assert!(
        ((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (9))
    );
    (*((CxxVector::front((h.ref_).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)) = 1;
    assert!(
        ((*((CxxVector::back((&mut h.vec_).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32))
            == (5))
    );
    let mut p: *mut CxxVector<i32> = (&mut h.vec_ as *mut CxxVector<i32>);
    assert!(((*CxxVector::data((p).bind_lvalue())) == (4)));
    (*((CxxVector::front(
        ((pick_0(LvalueRef::bind(&mut v), LvalueRef::bind(&mut h.vec_), false)).as_ptr()
            as *mut CxxVector<i32>)
            .bind_lvalue(),
    )
    .bind_lvalue())
    .as_ptr() as *mut i32)) = 7;
    assert!(
        ((*((CxxVector::element((&mut h.vec_).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (7))
    );
    let mut m: Map<i32, (i32, CxxVector<i32>)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    CxxVector::push_back_rvalue(
        (((m)
            .subscript_move((&mut (1)), || ZeroInitialization::zero_init())
            .bind_lvalue())
        .as_ptr() as *mut CxxVector<i32>)
            .bind_lvalue(),
        (&mut (8)).bind_rvalue(),
    );
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            ((*((Indirection::indirection(
                (temporary!(
                    __tmp_1,
                    (&raw mut __tmp_1).write(CxxVector::begin(
                        (((m)
                            .subscript_move((&mut (1)), || ZeroInitialization::zero_init())
                            .bind_lvalue())
                        .as_ptr() as *mut CxxVector<i32>)
                            .bind_lvalue()
                    ))
                ))
                .bind_lvalue_const()
            ))
            .as_ptr() as *mut i32))
                == (8))
        )
    };
    let c: *const CxxVector<i32> = &v;
    assert!(
        ((*((CxxVector::at_const((c).bind_lvalue_const(), (2_usize)).bind_lvalue_const()).as_ptr()
            as *const i32))
            == (3))
    );
    assert!(((sum_1(LvalueRef::bind(&v),)) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
