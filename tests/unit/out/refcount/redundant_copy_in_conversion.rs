extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn sink_0(it: BidirectionalIterator<(Value<i32>, Value<i32>)>) -> i32 {
    let it: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(it));
    let cit: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(
        <BidirectionalIterator<(Value<i32>, Value<i32>)>>::from(({ (*it.borrow()).clone() })),
    ));
    return if match (Rc::new(RefCell::new(<BidirectionalIterator<(
        Value<i32>,
        Value<i32>,
    )>>::from(({ (*it.borrow()).clone() }))))
    .as_pointer(),)
    {
        (__tmp_0,) => Cpp17EqualityComparable::is_equal(
            (cit.as_pointer()).bind_lvalue_const(),
            ((__tmp_0).clone()).bind_lvalue_const(),
        ),
    } {
        (*(*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
            .as_pointer()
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
    match (Rc::new(RefCell::new(0)).as_pointer(),) {
        (__tmp_1,) => ({ (*m.borrow_mut()).subscript_move(__tmp_1, || 0_i32) }),
    }
    .write(1);
    let end: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(
        m.as_pointer()
            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()),
    ));
    let it0: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(
        ({
            let __tmp_2: Value<i32> = Rc::new(RefCell::new(0));
            m.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.find(&__tmp_2.as_pointer()))
        }),
    ));
    let const_it: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(
        <BidirectionalIterator<(Value<i32>, Value<i32>)>>::from(({ (*it0.borrow()).clone() })),
    ));
    let mut r: i32 = if match (Rc::new(RefCell::new(<BidirectionalIterator<(
        Value<i32>,
        Value<i32>,
    )>>::from(({ (*end.borrow()).clone() }))))
    .as_pointer(),)
    {
        (__tmp_3,) => Cpp17EqualityComparable::is_equal(
            (const_it.as_pointer()).bind_lvalue_const(),
            ((__tmp_3).clone()).bind_lvalue_const(),
        ),
    } {
        0
    } else {
        1
    };
    r += ({
        sink_0({
            let __v: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CopyConstructible::copy_constructor(
                (__v.as_pointer()),
                (it0.as_pointer()).bind_lvalue_const(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    r += if Cpp17EqualityComparable::is_equal(
        (end.as_pointer()).bind_lvalue_const(),
        (end.as_pointer()).bind_lvalue_const(),
    ) {
        0
    } else {
        1
    };
    assert!((r == 2));
    object!(values, CxxVector<u32>, |values| Constructor::constructor(
        (values.clone()),
        ((Rc::new(RefCell::new(CxxInitializerList::new(
            [7_u32, 8_u32, 9_u32,]
        )))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(middle, RandomAccessIterator<u32>, |middle| {
        let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
        Addition::addition(
            (middle.clone()),
            (Rc::new(RefCell::new(CxxVector::begin(
                (values.as_pointer()).bind_lvalue(),
            )))
            .as_pointer())
            .bind_lvalue_const(),
            __n.as_pointer().bind_lvalue_const(),
        )
    });
    let const_middle: Value<RandomAccessIterator<u32>> = Rc::new(RefCell::new(
        <RandomAccessIterator<u32>>::from(({ (*middle.borrow()).clone() })),
    ));
    assert!(
        ((Indirection::indirection((const_middle.as_pointer()).bind_lvalue_const())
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
