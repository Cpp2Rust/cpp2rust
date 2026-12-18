extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let less: Value<libcc2rs::PartialOrdering> = Rc::new(RefCell::new(
        (*(libcc2rs::partial_ordering_less().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref()),
    ));
    let equivalent: Value<libcc2rs::PartialOrdering> = Rc::new(RefCell::new(
        (*(libcc2rs::partial_ordering_equivalent().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref()),
    ));
    let greater: Value<libcc2rs::PartialOrdering> = Rc::new(RefCell::new(
        (*(libcc2rs::partial_ordering_greater().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref()),
    ));
    let unordered: Value<libcc2rs::PartialOrdering> = Rc::new(RefCell::new(
        (*(libcc2rs::partial_ordering_unordered().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref()),
    ));
    assert!(
        (((libcc2rs::is_eq(({ (*equivalent.borrow()) })))
            && (!(libcc2rs::is_eq(({ (*less.borrow()) })))))
            && (!(libcc2rs::is_eq(({ (*unordered.borrow()) })))))
    );
    assert!(
        (((libcc2rs::is_neq(({ (*less.borrow()) })))
            && (libcc2rs::is_neq(({ (*unordered.borrow()) }))))
            && (!(libcc2rs::is_neq(({ (*equivalent.borrow()) })))))
    );
    assert!(
        (((libcc2rs::is_lt(({ (*less.borrow()) })))
            && (!(libcc2rs::is_lt(({ (*equivalent.borrow()) })))))
            && (!(libcc2rs::is_lt(({ (*unordered.borrow()) })))))
    );
    assert!(
        (((libcc2rs::is_lteq(({ (*less.borrow()) })))
            && (libcc2rs::is_lteq(({ (*equivalent.borrow()) }))))
            && (!(libcc2rs::is_lteq(({ (*greater.borrow()) })))))
    );
    assert!((!(libcc2rs::is_lteq(({ (*unordered.borrow()) })))));
    assert!(
        (((libcc2rs::is_gt(({ (*greater.borrow()) })))
            && (!(libcc2rs::is_gt(({ (*equivalent.borrow()) })))))
            && (!(libcc2rs::is_gt(({ (*unordered.borrow()) })))))
    );
    assert!(
        (((libcc2rs::is_gteq(({ (*greater.borrow()) })))
            && (libcc2rs::is_gteq(({ (*equivalent.borrow()) }))))
            && (!(libcc2rs::is_gteq(({ (*less.borrow()) })))))
    );
    assert!((!(libcc2rs::is_gteq(({ (*unordered.borrow()) })))));
}
pub fn test_1() {
    assert!(
        (libcc2rs::is_lt(
            (libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_less().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                })
            ))
        ))
    );
    assert!(
        (libcc2rs::is_eq(
            (libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                })
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            (libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::weak_ordering_greater().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                })
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            (libcc2rs::PartialOrdering::from(
                (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(1), &(2))))
            ))
        ))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
