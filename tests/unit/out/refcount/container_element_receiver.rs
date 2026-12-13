extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    CppRecord,
    VaArg,
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    CopyAssignable,
    MoveAssignable,
    Swappable,
)]
#[memberwise(move_constructor)]
#[byte_size(32)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<CxxVector<i32>>,
    #[offset(8)]
    #[byte_size(24)]
    pub vec_: CxxVector<i32>,
}
pub fn pick_0(
    a: Ptr<CxxVector<i32>>,
    b: Ptr<CxxVector<i32>>,
    mut first: bool,
) -> Ptr<CxxVector<i32>> {
    return if first { (a).clone() } else { (b).clone() };
}
pub fn sum_1(v: Ptr<CxxVector<i32>>) -> i32 {
    let mut total: i32 = 0;
    {
        object!(it, (RandomAccessIterator<i32>), |it| (it.clone()).write(
            CxxVector::begin_const(((v).clone()).bind_lvalue_const())
        ));
        'loop_: while {
            temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            NotEqualComparable::is_not_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_0,
                    (__tmp_0.as_pointer())
                        .write(CxxVector::end_const(((v).clone()).bind_lvalue_const()))
                ))
                .bind_lvalue_const(),
            )
        } {
            'for_body: {
                total += (({
                    let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Indirection::indirection(
                        __r.as_pointer(),
                        (it.as_pointer()).bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
                .read());
            }
            {
                let __r: Value<
                    <RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult,
                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PrefixIncrement::prefix_increment(
                    __r.as_pointer(),
                    (it.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()
            };
        }
    }
    return ({ total } + {
        (CxxVector::at_const(((v).clone()).bind_lvalue_const(), 0_usize).read())
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(h, (Holder), |h| {
        (field_ptr!(h.clone(), ref_)).write(v.as_pointer());
        Constructor::constructor(
            (field_ptr!(h.clone(), vec_)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([4, 5])))).decay(),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    assert!(
        ((CxxVector::data((({ (*h.borrow()).ref_.clone() }).clone()).bind_lvalue()).read()) == 1)
    );
    CxxVector::front((({ (*h.borrow()).ref_.clone() }).clone()).bind_lvalue()).write(9);
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 9));
    CxxVector::front((({ (*h.borrow()).ref_.clone() }).clone()).bind_lvalue()).write(1);
    assert!(((CxxVector::back((field_ptr!(h.as_pointer(), vec_)).bind_lvalue()).read()) == 5));
    let mut p: Ptr<CxxVector<i32>> = (field_ptr!(h.as_pointer(), vec_));
    assert!(((CxxVector::data(((p).clone()).bind_lvalue()).read()) == 4));
    CxxVector::front(
        ({ pick_0(v.as_pointer(), field_ptr!(h.as_pointer(), vec_), false) }).bind_lvalue(),
    )
    .write(7);
    assert!(
        ((CxxVector::element((field_ptr!(h.as_pointer(), vec_)).bind_lvalue(), 0_usize).read())
            == 7)
    );
    let m: Value<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m =
        std::mem::DropGuard::new(m.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    CxxVector::push_back_rvalue(
        (match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_1,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_1, || CxxVector::zero_init()) })
            }
        })
        .bind_lvalue(),
        ((Rc::new(RefCell::new(8))).as_pointer()).bind_rvalue(),
    );
    {
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (temporary!(
                        __tmp_2,
                        (__tmp_2.as_pointer()).write(CxxVector::begin(
                            (match ((Rc::new(RefCell::new(1))).as_pointer(),) {
                                (__tmp_3,) => {
                                    ({
                                        (*m.borrow_mut())
                                            .subscript_move(__tmp_3, || CxxVector::zero_init())
                                    })
                                }
                            })
                            .bind_lvalue()
                        ))
                    ))
                    .bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer()
            .read())
                == 8)
        )
    };
    let c: Ptr<CxxVector<i32>> = v.as_pointer();
    assert!(((CxxVector::at_const(((c).clone()).bind_lvalue_const(), 2_usize).read()) == 3));
    assert!((({ sum_1(v.as_pointer(),) }) == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
