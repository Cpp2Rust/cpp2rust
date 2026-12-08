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
    let v: Value<CxxVector<CxxVector<i32>>> = Rc::new(RefCell::new({
        object!(
            __v,
            CxxVector::<CxxVector<i32>, CxxStdAllocator<CxxVector<i32>>>
        );
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::resize((v.as_pointer()).bind_lvalue(), 2_usize);
    CxxVector::resize(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        2_usize,
    );
    CxxVector::resize(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
        1_usize,
    );
    CxxVector::element(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        0_usize,
    )
    .write(1);
    CxxVector::element(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        1_usize,
    )
    .write(5);
    CxxVector::element(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
        0_usize,
    )
    .write(6);
    'loop_: for v2 in Iterator::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let v2: Ptr<CxxVector<i32>> =
            Indirection::indirection(((v2).clone()).bind_lvalue_const()).as_pointer();
        'loop_: for i in Iterator::new(
            CxxVector::begin(((v2).clone()).bind_lvalue()),
            CxxVector::end(((v2).clone()).bind_lvalue()),
        ) {
            let i: Ptr<i32> =
                Indirection::indirection(((i).clone()).bind_lvalue_const()).as_pointer();
            PrefixIncrement::prefix_increment(((i).clone()).bind_lvalue());
        }
    }
    'loop_: for v2 in Iterator::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let v2: Ptr<CxxVector<i32>> =
            Indirection::indirection(((v2).clone()).bind_lvalue_const()).as_pointer();
        'loop_: for i in Iterator::new(
            CxxVector::begin(((v2).clone()).bind_lvalue()),
            CxxVector::end(((v2).clone()).bind_lvalue()),
        ) {
            let mut i: i32 = (Indirection::indirection(((i).clone()).bind_lvalue_const())
                .as_pointer()
                .read());
            printf!(b"%d\n", (i + 3));
        }
    }
    'loop_: for v2 in Iterator::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let v2: Value<CxxVector<i32>> = Rc::new(RefCell::new({
            object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
                CopyConstructible::copy_constructor(
                    __this,
                    (Indirection::indirection(((v2).clone()).bind_lvalue_const()).as_pointer())
                        .bind_lvalue_const(),
                )
            });
            move_constructed(&__v.as_pointer())
        }));
        'loop_: for i in Iterator::new(
            CxxVector::begin((v2.as_pointer()).bind_lvalue()),
            CxxVector::end((v2.as_pointer()).bind_lvalue()),
        ) {
            let mut i: i32 = (Indirection::indirection(((i).clone()).bind_lvalue_const())
                .as_pointer()
                .read());
            printf!(b"%d\n", i);
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
