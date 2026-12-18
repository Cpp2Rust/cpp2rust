extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let less: Ptr<libcc2rs::WeakOrdering> =
        (libcc2rs::weak_ordering_less().bind_lvalue_const()).as_pointer();
    let greater: Ptr<libcc2rs::WeakOrdering> =
        (libcc2rs::weak_ordering_greater().bind_lvalue_const()).as_pointer();
    assert!(
        ({ (less).clone() } == {
            ((libcc2rs::weak_ordering_less().bind_lvalue_const()).as_pointer())
        })
    );
    assert!(({ (less).clone() } != { (greater).clone() }));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::weak_ordering_equivalent().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::weak_ordering_equivalent().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        (!({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::weak_ordering_less().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::weak_ordering_greater().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        }))
    );
}
pub fn test_1() {
    let less: Value<libcc2rs::PartialOrdering> =
        Rc::new(RefCell::new(libcc2rs::PartialOrdering::from(
            ({
                (*(libcc2rs::weak_ordering_less().bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
            }),
        )));
    let equivalent: Value<libcc2rs::PartialOrdering> =
        Rc::new(RefCell::new(libcc2rs::PartialOrdering::from(
            ({
                (*(libcc2rs::weak_ordering_equivalent().bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
            }),
        )));
    let greater: Value<libcc2rs::PartialOrdering> =
        Rc::new(RefCell::new(libcc2rs::PartialOrdering::from(
            ({
                (*(libcc2rs::weak_ordering_greater().bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
            }),
        )));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(({ (*less.borrow()) }));
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::partial_ordering_less().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(({ (*equivalent.borrow()) }));
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::partial_ordering_equivalent().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(({ (*greater.borrow()) }));
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::partial_ordering_greater().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
}
pub fn test_2() {
    let less: Value<libcc2rs::WeakOrdering> = Rc::new(RefCell::new(
        (*(libcc2rs::weak_ordering_less().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref()),
    ));
    let equivalent: Value<libcc2rs::WeakOrdering> = Rc::new(RefCell::new(
        (*(libcc2rs::weak_ordering_equivalent().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref()),
    ));
    let greater: Value<libcc2rs::WeakOrdering> = Rc::new(RefCell::new(
        (*(libcc2rs::weak_ordering_greater().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref()),
    ));
    assert!(
        (((((libcc2rs::is_lt(({ (*less.borrow()) })))
            && (libcc2rs::is_lteq(({ (*less.borrow()) }))))
            && (!(libcc2rs::is_eq(({ (*less.borrow()) })))))
            && (!(libcc2rs::is_gt(({ (*less.borrow()) })))))
            && (!(libcc2rs::is_gteq(({ (*less.borrow()) })))))
    );
    assert!(
        (((libcc2rs::is_eq(({ (*equivalent.borrow()) })))
            && (libcc2rs::is_lteq(({ (*equivalent.borrow()) }))))
            && (libcc2rs::is_gteq(({ (*equivalent.borrow()) }))))
    );
    assert!(
        ((!(libcc2rs::is_lt(({ (*equivalent.borrow()) }))))
            && (!(libcc2rs::is_gt(({ (*equivalent.borrow()) })))))
    );
    assert!(
        ((((libcc2rs::is_gt(({ (*greater.borrow()) })))
            && (libcc2rs::is_gteq(({ (*greater.borrow()) }))))
            && (!(libcc2rs::is_eq(({ (*greater.borrow()) })))))
            && (!(libcc2rs::is_lt(({ (*greater.borrow()) })))))
    );
    assert!((!(libcc2rs::is_eq(({ (*greater.borrow()) })))));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
