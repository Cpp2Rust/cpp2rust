extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut N: i32 = 10000;
    let sentinel: Value<i32> = Rc::new(RefCell::new((N / 2)));
    object!(m, (Map<i32, (Value<i32>, Value<i32>)>), |m| (m.clone())
        .write(Map::new()));
    let __rhs = (*sentinel.borrow());
    ({ (*m.borrow_mut()).subscript((sentinel.as_pointer()), || 0_i32) }).write(__rhs);
    object!(
        it,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |it| {
            (it.clone()).write(
                (m.as_pointer()).with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| {
                    __m.find(&(sentinel.as_pointer()))
                }),
            )
        }
    );
    let mut p: Ptr<i32> = {
        temporary!(__tmp_0: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((*(temporary!(
            __tmp_0,
            (__tmp_0.as_pointer()).write(
                Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
            )
        )
        .read())
        .upgrade()
        .deref())
        .1
        .as_pointer())
    };
    {
        temporary!(__tmp_1: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((*(*(temporary!(
                    __tmp_1,
                    (__tmp_1.as_pointer()).write(
                        Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .upgrade()
                .deref())
                .1
                .borrow())
                    == (*sentinel.borrow()))
                    && (!(Ptr::<i8>::from_string_literal(
                        b"iterator does not have correct value before insert",
                    ))
                    .is_null())
            })
        )
    };
    assert!(
        ({
            ({ (p.read()) } == { (*sentinel.borrow()) })
                && (!(Ptr::<i8>::from_string_literal(
                    b"pointer does not have correct value before insert",
                ))
                .is_null())
        })
    );
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < (*sentinel.borrow())) {
            'for_body: {
                let __rhs = (*i.borrow());
                ({ (*m.borrow_mut()).subscript((i.as_pointer()), || 0_i32) }).write(__rhs);
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    {
        let i: Value<i32> = Rc::new(RefCell::new(((*sentinel.borrow()) + 1)));
        'loop_: while ((*i.borrow()) <= N) {
            'for_body: {
                let __rhs = (*i.borrow());
                ({ (*m.borrow_mut()).subscript((i.as_pointer()), || 0_i32) }).write(__rhs);
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    {
        temporary!(__tmp_2: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((*(*(temporary!(
                    __tmp_2,
                    (__tmp_2.as_pointer()).write(
                        Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .upgrade()
                .deref())
                .1
                .borrow())
                    != 0)
                    && (!(Ptr::<i8>::from_string_literal(
                        b"in refcount, iterator points to index 0 instead of sentinel",
                    ))
                    .is_null())
            })
        )
    };
    {
        temporary!(__tmp_3: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((*(*(temporary!(
                    __tmp_3,
                    (__tmp_3.as_pointer()).write(
                        Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .upgrade()
                .deref())
                .1
                .borrow())
                    == (*sentinel.borrow()))
                    && (!(Ptr::<i8>::from_string_literal(
                        b"iterator does not have correct value after insert",
                    ))
                    .is_null())
            })
        )
    };
    assert!(
        ({
            ({ (p.read()) } == { (*sentinel.borrow()) })
                && (!(Ptr::<i8>::from_string_literal(
                    b"pointer does not have correct value after insert",
                ))
                .is_null())
        })
    );
    {
        temporary!(__tmp_4: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (*(*(temporary!(
            __tmp_4,
            (__tmp_4.as_pointer()).write(
                Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
            )
        )
        .read())
        .upgrade()
        .deref())
        .1
        .borrow_mut()) = 57005
    };
    assert!(
        ((({ (*m.borrow_mut()).subscript((sentinel.as_pointer()), || 0_i32) }).read()) == 57005)
    );
    assert!(((p.read()) == 57005));
    {
        temporary!(__tmp_5: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(__tmp_5, (__tmp_5.as_pointer()).write((*m.borrow()).len())).read())
                == (((N + 1) as u32) as usize))
        )
    };
    let mut prev: i32 = -1_i32;
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<i32>, Value<i32>)>),
            |__begin1| (__begin1.clone()).write(
                (m.as_pointer()).with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<i32>, Value<i32>)>),
            |__end1| (__end1.clone())
                .write((m.as_pointer()).with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()))
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let pair: Ptr<(Value<i32>, Value<i32>)> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            assert!(({ ({ (*(*pair.upgrade().deref()).0.borrow()) } > { prev }) }));
            prev = (*(*pair.upgrade().deref()).0.borrow());
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
