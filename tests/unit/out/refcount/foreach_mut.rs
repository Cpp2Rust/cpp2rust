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
    object!(v1, CxxVector<i32>, |v1| {
        DefaultConstructible::default_constructor((v1.clone()))
    });
    {
        temporary!(__tmp_0: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v1.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(1)));
                __tmp_0.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v1.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_1 = Rc::new(RefCell::new(2)));
                __tmp_1.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_2: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v1.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_2 = Rc::new(RefCell::new(3)));
                __tmp_2.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    let mut sum: i32 = 0;
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((v1.as_pointer()).bind_lvalue()),
            CxxVector::end((v1.as_pointer()).bind_lvalue()),
        ) {
            let mut x: i32 = (Indirection::indirection(((__begin1).clone()).bind_lvalue_const())
                .as_pointer()
                .read());
            sum += (*x.prefix_inc());
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((v1.as_pointer()).bind_lvalue()),
            CxxVector::end((v1.as_pointer()).bind_lvalue()),
        ) {
            let mut x: i32 = (Indirection::indirection(((__begin1).clone()).bind_lvalue_const())
                .as_pointer()
                .read());
            sum += x;
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((v1.as_pointer()).bind_lvalue()),
            CxxVector::end((v1.as_pointer()).bind_lvalue()),
        ) {
            let x: Ptr<i32> =
                Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
            {
                x.with_mut(|__v| *__v = *__v + 10)
            };
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((v1.as_pointer()).bind_lvalue()),
            CxxVector::end((v1.as_pointer()).bind_lvalue()),
        ) {
            let x: Ptr<i32> =
                Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
            sum += (x.read());
        }
    }
    object!(v2, CxxVector<Ptr<i32>>, |v2| {
        DefaultConstructible::default_constructor((v2.clone()))
    });
    {
        temporary!(__tmp_3: Value<Ptr< i32 > >);
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind_lvalue(),
            ({
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new(
                        (CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize))
                    ))
                );
                __tmp_3.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_4: Value<Ptr< i32 > >);
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind_lvalue(),
            ({
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new(
                        (CxxVector::element((v1.as_pointer()).bind_lvalue(), 1_usize))
                    ))
                );
                __tmp_4.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_5: Value<Ptr< i32 > >);
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind_lvalue(),
            ({
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new(
                        (CxxVector::element((v1.as_pointer()).bind_lvalue(), 2_usize))
                    ))
                );
                __tmp_5.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((v2.as_pointer()).bind_lvalue()),
            CxxVector::end((v2.as_pointer()).bind_lvalue()),
        ) {
            let mut p: Ptr<i32> =
                (Indirection::indirection(((__begin1).clone()).bind_lvalue_const())
                    .as_pointer()
                    .read());
            {
                p.with_mut(|__v| *__v = *__v + 5)
            };
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((v2.as_pointer()).bind_lvalue()),
            CxxVector::end((v2.as_pointer()).bind_lvalue()),
        ) {
            let mut p: Ptr<i32> =
                (Indirection::indirection(((__begin1).clone()).bind_lvalue_const())
                    .as_pointer()
                    .read());
            sum += (p.read());
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((v2.as_pointer()).bind_lvalue()),
            CxxVector::end((v2.as_pointer()).bind_lvalue()),
        ) {
            let mut p: Ptr<i32> =
                (Indirection::indirection(((__begin1).clone()).bind_lvalue_const())
                    .as_pointer()
                    .read());
            {
                p.with_mut(|__v| *__v = *__v + 5)
            };
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((v2.as_pointer()).bind_lvalue()),
            CxxVector::end((v2.as_pointer()).bind_lvalue()),
        ) {
            let mut p: Ptr<i32> =
                (Indirection::indirection(((__begin1).clone()).bind_lvalue_const())
                    .as_pointer()
                    .read());
            sum += (p.read());
        }
    }
    assert!((sum == 168));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
