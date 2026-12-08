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
    let v: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>);
        move_constructed(&__v.as_pointer())
    }));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_0.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_1.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_2.as_pointer()).bind_rvalue(),
        )
    });
    let mut square: i32 = 0;
    'loop_: for e1 in Iterator::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let mut e1: i32 = (Indirection::indirection(((e1).clone()).bind_lvalue_const())
            .as_pointer()
            .read());
        'loop_: for e2 in Iterator::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
            CxxVector::end((v.as_pointer()).bind_lvalue()),
        ) {
            let mut e2: i32 = (Indirection::indirection(((e2).clone()).bind_lvalue_const())
                .as_pointer()
                .read());
            square += (e1 * e2);
        }
    }
    'loop_: for e1 in Iterator::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let e1: Ptr<i32> =
            Indirection::indirection(((e1).clone()).bind_lvalue_const()).as_pointer();
        'loop_: for e2 in Iterator::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
            CxxVector::end((v.as_pointer()).bind_lvalue()),
        ) {
            let e2: Ptr<i32> =
                Indirection::indirection(((e2).clone()).bind_lvalue_const()).as_pointer();
            square += ({ (e1.read()) } * { (e2.read()) });
        }
    }
    'loop_: for e1 in Iterator::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let e1: Ptr<i32> =
            Indirection::indirection(((e1).clone()).bind_lvalue_const()).as_pointer();
        'loop_: for e2 in Iterator::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
            CxxVector::end((v.as_pointer()).bind_lvalue()),
        ) {
            let e2: Ptr<i32> =
                Indirection::indirection(((e2).clone()).bind_lvalue_const()).as_pointer();
            square += ({ (e1.read()) } * { (e2.read()) });
        }
    }
    'loop_: for e1 in Iterator::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let e1: Ptr<i32> =
            Indirection::indirection(((e1).clone()).bind_lvalue_const()).as_pointer();
        'loop_: for e2 in Iterator::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
            CxxVector::end((v.as_pointer()).bind_lvalue()),
        ) {
            let e2: Ptr<i32> =
                Indirection::indirection(((e2).clone()).bind_lvalue_const()).as_pointer();
            square += ({ (e1.read()) } * { (e2.read()) });
        }
    }
    let m: Value<CxxVector<CxxVector<i32>>> = Rc::new(RefCell::new({
        object!(
            __v,
            CxxVector::<CxxVector<i32>, CxxStdAllocator<CxxVector<i32>>>
        );
        move_constructed(&__v.as_pointer())
    }));
    let v1: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>);
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind_lvalue(),
        (v1.as_pointer()).bind_rvalue(),
    );
    let v2: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>);
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind_lvalue(),
        (v2.as_pointer()).bind_rvalue(),
    );
    let v3: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>);
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind_lvalue(),
        (v3.as_pointer()).bind_rvalue(),
    );
    'loop_: for row in Iterator::new(
        CxxVector::begin((m.as_pointer()).bind_lvalue()),
        CxxVector::end((m.as_pointer()).bind_lvalue()),
    ) {
        let row: Ptr<CxxVector<i32>> =
            Indirection::indirection(((row).clone()).bind_lvalue_const()).as_pointer();
        'loop_: for col in Iterator::new(
            CxxVector::begin(((row).clone()).bind_lvalue()),
            CxxVector::end(((row).clone()).bind_lvalue()),
        ) {
            let col: Ptr<i32> =
                Indirection::indirection(((col).clone()).bind_lvalue_const()).as_pointer();
            square += (col.read());
        }
    }
    assert!((square == 144));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
