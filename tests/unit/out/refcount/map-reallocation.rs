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
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = std::mem::DropGuard::new(m.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let __rhs = (*sentinel.borrow());
    ({
        (*m.borrow_mut())
            .subscript((sentinel.as_pointer()), || 0_i32)
            .bind_lvalue()
    })
    .as_pointer()
    .write(__rhs);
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
    let mut p: Ptr<i32> = (({
        (*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref())
        .1
        .as_pointer()
        .bind_lvalue_const()
    })
    .as_pointer());
    assert!(
        ({
            ((({
                (*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
                .1
                .as_pointer()
                .bind_lvalue_const()
            })
            .as_pointer()
            .read())
                == (*sentinel.borrow()))
                && (!(Ptr::<i8>::from_string_literal(
                    b"iterator does not have correct value before insert",
                ))
                .is_null())
        })
    );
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
                ({
                    (*m.borrow_mut())
                        .subscript((i.as_pointer()), || 0_i32)
                        .bind_lvalue()
                })
                .as_pointer()
                .write(__rhs);
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    {
        let i: Value<i32> = Rc::new(RefCell::new(((*sentinel.borrow()) + 1)));
        'loop_: while ((*i.borrow()) <= N) {
            'for_body: {
                let __rhs = (*i.borrow());
                ({
                    (*m.borrow_mut())
                        .subscript((i.as_pointer()), || 0_i32)
                        .bind_lvalue()
                })
                .as_pointer()
                .write(__rhs);
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    assert!(
        (((({
            (*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref())
            .1
            .as_pointer()
            .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            != 0)
            && (!(Ptr::<i8>::from_string_literal(
                b"in refcount, iterator points to index 0 instead of sentinel"
            ))
            .is_null()))
    );
    assert!(
        ({
            ((({
                (*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
                .1
                .as_pointer()
                .bind_lvalue_const()
            })
            .as_pointer()
            .read())
                == (*sentinel.borrow()))
                && (!(Ptr::<i8>::from_string_literal(
                    b"iterator does not have correct value after insert",
                ))
                .is_null())
        })
    );
    assert!(
        ({
            ({ (p.read()) } == { (*sentinel.borrow()) })
                && (!(Ptr::<i8>::from_string_literal(
                    b"pointer does not have correct value after insert",
                ))
                .is_null())
        })
    );
    ({
        (*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref())
        .1
        .as_pointer()
        .bind_lvalue_const()
    })
    .as_pointer()
    .write(57005);
    assert!(
        ((({
            (*m.borrow_mut())
                .subscript((sentinel.as_pointer()), || 0_i32)
                .bind_lvalue()
        })
        .as_pointer()
        .read())
            == 57005)
    );
    assert!(((p.read()) == 57005));
    assert!(({ ((*m.borrow()).len() == (((N + 1) as u32) as usize)) }));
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
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            assert!(
                ({
                    (({ (*pair.upgrade().deref()).0.as_pointer().bind_lvalue_const() })
                        .as_pointer()
                        .read())
                } > { prev })
            );
            prev = (({ (*pair.upgrade().deref()).0.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read());
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
