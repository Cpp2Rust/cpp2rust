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
    let mut sentinel: i32 = (N / 2);
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    ({ (*m.borrow_mut()).subscript((sentinel), || 0_i32) }).write(sentinel);
    let it: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
        Rc::new(RefCell::new(Map::find((m.as_pointer()), (sentinel))));
    let mut p: Ptr<i32> = ((*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
        .as_pointer()
        .upgrade()
        .deref())
    .1
    .as_pointer());
    assert!(
        ({
            ((*(*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref())
            .1
            .borrow())
                == sentinel)
                && (!(Ptr::<i8>::from_string_literal(
                    b"iterator does not have correct value before insert",
                ))
                .is_null())
        })
    );
    assert!(
        (({ (p.read()) } == { sentinel })
            && (!(Ptr::<i8>::from_string_literal(
                b"pointer does not have correct value before insert"
            ))
            .is_null()))
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < sentinel) {
            'for_body: {
                ({ (*m.borrow_mut()).subscript((i), || 0_i32) }).write(i);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = (sentinel + 1);
        'loop_: while (i <= N) {
            'for_body: {
                ({ (*m.borrow_mut()).subscript((i), || 0_i32) }).write(i);
            }
            i.prefix_inc();
        }
    }
    assert!(
        ({
            ((*(*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                .as_pointer()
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
    );
    assert!(
        ({
            ((*(*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref())
            .1
            .borrow())
                == sentinel)
                && (!(Ptr::<i8>::from_string_literal(
                    b"iterator does not have correct value after insert",
                ))
                .is_null())
        })
    );
    assert!(
        (({ (p.read()) } == { sentinel })
            && (!(Ptr::<i8>::from_string_literal(
                b"pointer does not have correct value after insert"
            ))
            .is_null()))
    );
    (*(*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
        .as_pointer()
        .upgrade()
        .deref())
    .1
    .borrow_mut()) = 57005;
    assert!(((({ (*m.borrow_mut()).subscript((sentinel), || 0_i32) }).read()) == 57005));
    assert!(((p.read()) == 57005));
    assert!(({ ((*m.borrow()).len() == (((N + 1) as u32) as usize)) }));
    let mut prev: i32 = -1_i32;
    {
        let __begin1: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(Map::begin((m.as_pointer()))));
        let __end1: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(Map::end((m.as_pointer()))));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let pair: Ptr<(Value<i32>, Value<i32>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            assert!(({ ({ (*(*pair.upgrade().deref()).0.borrow()) } > { prev }) }));
            prev = (*(*pair.upgrade().deref()).0.borrow());
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
