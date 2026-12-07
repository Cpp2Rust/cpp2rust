extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
#[derive(Conversions)]
#[conversions(copy, move)]
#[byte_size(32)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<CxxVector<i32, CxxStdAllocator<i32>>>,
    #[offset(8)]
    #[byte_size(24)]
    pub vec_: CxxVector<i32, CxxStdAllocator<i32>>,
}
pub fn pick_0(
    a: Ptr<CxxVector<i32, CxxStdAllocator<i32>>>,
    b: Ptr<CxxVector<i32, CxxStdAllocator<i32>>>,
    mut first: bool,
) -> Ptr<CxxVector<i32, CxxStdAllocator<i32>>> {
    return if first { (a).clone() } else { (b).clone() };
}
pub fn sum_1(v: Ptr<CxxVector<i32, CxxStdAllocator<i32>>>) -> i32 {
    let mut total: i32 = 0;
    {
        let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin_const(
            ((v).clone()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
        )));
        'loop_: while match (Rc::new(RefCell::new(CxxVector::end_const(
            ((v).clone()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
        )))
        .as_pointer(),)
        {
            (__tmp_0,) => NotEqualComparable::is_not_equal(
                (it.as_pointer()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
                ((__tmp_0).clone()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
            ),
        } {
            'for_body: {
                total += (({ (*it.borrow()).iter_deref() }).read());
            }
            {
                (*it.borrow_mut()).iter_inc();
            };
        }
    }
    return ({ total } + {
        (CxxVector::at_const(
            ((v).clone()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
            0_usize,
        )
        .read())
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , 3 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let h: Value<Holder> = Rc::new(RefCell::new(Holder {
        ref_: v.as_pointer(),
        vec_: {
            object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 4 , 5 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
            move_constructed(&__v.as_pointer())
        },
    }));
    assert!(
        ((CxxVector::data(
            (({ (*h.borrow()).ref_.clone() }).clone())
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
        )
        .read())
            == 1)
    );
    CxxVector::front(
        (({ (*h.borrow()).ref_.clone() }).clone())
            .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    )
    .write(9);
    assert!(
        ((CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 9)
    );
    CxxVector::front(
        (({ (*h.borrow()).ref_.clone() }).clone())
            .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    )
    .write(1);
    assert!(
        ((CxxVector::back(
            (field_ptr!(h.as_pointer(), vec_))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
        )
        .read())
            == 5)
    );
    let mut p: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> = (field_ptr!(h.as_pointer(), vec_));
    assert!(
        ((CxxVector::data(
            ((p).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
        )
        .read())
            == 4)
    );
    CxxVector::front(
        ({ pick_0(v.as_pointer(), field_ptr!(h.as_pointer(), vec_), false) })
            .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    )
    .write(7);
    assert!(
        ((CxxVector::element(
            (field_ptr!(h.as_pointer(), vec_))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 7)
    );
    let m: Value<Map<i32, (Value<i32>, Value<CxxVector<i32, CxxStdAllocator<i32>>>)>> =
        Rc::new(RefCell::new(Map::new()));
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(8));
        CxxVector::push_back_rvalue(
            (match (Rc::new(RefCell::new(1)).as_pointer(),) {
                (__tmp_1,) => {
                    ({
                        (*m.borrow_mut()).subscript_move(
                            __tmp_1,
                            |__k| cpp_move!(__k),
                            || CxxVector::zero_init(),
                        )
                    })
                }
            })
            .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_2.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    assert!(
        ((CxxVector::begin(
            (match (Rc::new(RefCell::new(1)).as_pointer(),) {
                (__tmp_3,) => {
                    ({
                        (*m.borrow_mut()).subscript_move(
                            __tmp_3,
                            |__k| cpp_move!(__k),
                            || CxxVector::zero_init(),
                        )
                    })
                }
            })
            .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
        )
        .iter_deref()
        .read())
            == 8)
    );
    let c: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> = v.as_pointer();
    assert!(
        ((CxxVector::at_const(
            ((c).clone()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
            2_usize
        )
        .read())
            == 3)
    );
    assert!((({ sum_1(v.as_pointer(),) }) == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
