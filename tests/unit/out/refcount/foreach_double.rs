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
    object!(v, std_vector_int__std_allocator_int__, |v| {
        DefaultConstructible::default_constructor(Ptr::clone(&v.clone()))
    });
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
    'loop_: for e1 in IterRange::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let mut e1: i32 = (e1.iter_deref().read());
        'loop_: for e2 in IterRange::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
            CxxVector::end((v.as_pointer()).bind_lvalue()),
        ) {
            let mut e2: i32 = (e2.iter_deref().read());
            square += (e1 * e2);
        }
    }
    'loop_: for e1 in IterRange::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let e1: Ptr<i32> = e1.iter_deref();
        'loop_: for e2 in IterRange::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
            CxxVector::end((v.as_pointer()).bind_lvalue()),
        ) {
            let e2: Ptr<i32> = e2.iter_deref();
            square += ({ (e1.read()) } * { (e2.read()) });
        }
    }
    'loop_: for e1 in IterRange::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let e1: Ptr<i32> = e1.iter_deref();
        'loop_: for e2 in IterRange::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
            CxxVector::end((v.as_pointer()).bind_lvalue()),
        ) {
            let e2: Ptr<i32> = e2.iter_deref();
            square += ({ (e1.read()) } * { (e2.read()) });
        }
    }
    'loop_: for e1 in IterRange::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let e1: Ptr<i32> = e1.iter_deref();
        'loop_: for e2 in IterRange::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
            CxxVector::end((v.as_pointer()).bind_lvalue()),
        ) {
            let e2: Ptr<i32> = e2.iter_deref();
            square += ({ (e1.read()) } * { (e2.read()) });
        }
    }
    object!(m, std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int____, |m| DefaultConstructible::default_constructor(Ptr::clone(&m.clone())) );
    object!(v1, std_vector_int__std_allocator_int__, |v1| {
        DefaultConstructible::default_constructor(Ptr::clone(&v1.clone()))
    });
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind_lvalue(),
        (v1.as_pointer()).bind_rvalue(),
    );
    object!(v2, std_vector_int__std_allocator_int__, |v2| {
        DefaultConstructible::default_constructor(Ptr::clone(&v2.clone()))
    });
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind_lvalue(),
        (v2.as_pointer()).bind_rvalue(),
    );
    object!(v3, std_vector_int__std_allocator_int__, |v3| {
        DefaultConstructible::default_constructor(Ptr::clone(&v3.clone()))
    });
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind_lvalue(),
        (v3.as_pointer()).bind_rvalue(),
    );
    'loop_: for row in IterRange::new(
        CxxVector::begin((m.as_pointer()).bind_lvalue()),
        CxxVector::end((m.as_pointer()).bind_lvalue()),
    ) {
        let row: Ptr<CxxVector<i32>> = row.iter_deref();
        'loop_: for col in IterRange::new(
            CxxVector::begin(((row).clone()).bind_lvalue()),
            CxxVector::end(((row).clone()).bind_lvalue()),
        ) {
            let col: Ptr<i32> = col.iter_deref();
            square += (col.read());
        }
    }
    assert!((square == 144));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
