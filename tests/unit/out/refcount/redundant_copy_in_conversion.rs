extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn sink_0(it: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i32>)>>) -> i32 {
    let it = it.as_pointer();
    object!(
        cit,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |cit| CopyConstructible::copy_constructor(
            (cit.clone()),
            ((it).clone()).bind_lvalue_const()
        )
    );
    return if {
        temporary!(__tmp_0: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (cit.as_pointer()).bind_lvalue_const(),
            (temporary!(
                __tmp_0,
                CopyConstructible::copy_constructor(
                    (__tmp_0.as_pointer()),
                    ((it).clone()).bind_lvalue_const()
                )
            ))
            .bind_lvalue_const(),
        )
    } {
        (*(*{
            let __r: Value<
                <BidirectionalIterator<(Value<i32>, Value<i32>)> as Indirection>::IndirectionResult,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), ((it).clone()).bind_lvalue_const());
            Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()
        }
        .upgrade()
        .deref())
        .1
        .borrow())
    } else {
        0
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m =
        std::mem::DropGuard::new(m.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_2 = Rc::new(RefCell::new(0))),) {
            (__tmp_1,) => ({ (*m.borrow_mut()).subscript_move(__tmp_1, || 0_i32) }),
        }
        .write(1)
    };
    object!(
        end,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |end| (end.clone()).write(
            m.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end())
        )
    );
    object!(
        it0,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |it0| {
            temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_4 = Rc::new(RefCell::new(0))),) {
                (__tmp_3,) => {
                    (it0.clone()).write(m.as_pointer().with(
                        |__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.find(&(__tmp_3).clone()),
                    ))
                }
            }
        }
    );
    object!(
        const_it,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |const_it| CopyConstructible::copy_constructor(
            (const_it.clone()),
            (it0.as_pointer()).bind_lvalue_const()
        )
    );
    let mut r: i32 = if {
        temporary!(__tmp_5: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (const_it.as_pointer()).bind_lvalue_const(),
            (temporary!(
                __tmp_5,
                CopyConstructible::copy_constructor(
                    (__tmp_5.as_pointer()),
                    (end.as_pointer()).bind_lvalue_const()
                )
            ))
            .bind_lvalue_const(),
        )
    } {
        0
    } else {
        1
    };
    {
        temporary!(__tmp_6: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        r += ({
            temporary!(
                __tmp_6,
                CopyConstructible::copy_constructor(
                    (__tmp_6.as_pointer()),
                    (it0.as_pointer()).bind_lvalue_const()
                )
            );
            sink_0(ParameterObject::bind(__tmp_6.as_pointer()))
        })
    };
    r += if Cpp17EqualityComparable::is_equal(
        (end.as_pointer()).bind_lvalue_const(),
        (end.as_pointer()).bind_lvalue_const(),
    ) {
        0
    } else {
        1
    };
    assert!((r == 2));
    object!(values, (CxxVector<u32>), |values| Constructor::constructor(
        (values.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([7_u32, 8_u32, 9_u32,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(middle, (RandomAccessIterator<u32>), |middle| {
        temporary!(__tmp_7: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
            Addition::addition(
                (middle.clone()),
                (temporary!(
                    __tmp_7,
                    (__tmp_7.as_pointer())
                        .write(CxxVector::begin((values.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    });
    object!(const_middle, (RandomAccessIterator<u32>), |const_middle| {
        CopyConstructible::copy_constructor(
            (const_middle.clone()),
            (middle.as_pointer()).bind_lvalue_const(),
        )
    });
    assert!(
        ((({
            let __r: Value<<RandomAccessIterator<u32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(
                __r.as_pointer(),
                (const_middle.as_pointer()).bind_lvalue_const(),
            );
            Rc::try_unwrap(__r).ok().unwrap().into_inner()
        })
        .as_pointer()
        .read())
            == 8_u32)
    );
    assert!(Cpp17EqualityComparable::is_equal(
        (const_middle.as_pointer()).bind_lvalue_const(),
        (middle.as_pointer()).bind_lvalue_const()
    ));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
