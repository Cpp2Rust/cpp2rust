extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fn_0(
    v: Ptr<CxxVector<i32, CxxStdAllocator<i32>>>,
    v3: CxxVector<i32, CxxStdAllocator<i32>>,
) {
    let v3: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new(v3));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(20));
        CxxVector::push_back_rvalue(
            ((v).clone()).bind_lvalue(),
            (__tmp_0.as_pointer()).bind_rvalue(),
        )
    });
    let mut x: i32 = 0_i32;
    let v2: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>);
        move_constructed(&__v.as_pointer())
    }));
    let mut v4: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> = (v3.as_pointer());
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(0));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind_lvalue(),
            (__tmp_1.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind_lvalue(),
            (__tmp_2.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind_lvalue(),
            (__tmp_3.as_pointer()).bind_rvalue(),
        )
    });
    x = (CxxVector::element(((v).clone()).bind_lvalue(), 2_usize).read());
    CxxVector::element((v2.as_pointer()).bind_lvalue(), 0_usize).write(1);
    CxxVector::element(
        (if true { (v3.as_pointer()) } else { (v).clone() }).bind_lvalue(),
        0_usize,
    )
    .write(7);
    CopyAssignable::copy_assign(
        (v2.as_pointer()).bind_lvalue().as_pointer(),
        ((v).clone()).bind_lvalue_const(),
    );
    CxxVector::element(((v4).clone()).bind_lvalue(), 1_usize).write(13);
    assert!((x == 6));
    assert!(((CxxVector::front(((v).clone()).bind_lvalue()).read()) == 4));
    assert!(((CxxVector::element(((v).clone()).bind_lvalue(), 1_usize).read()) == 5));
    assert!(((CxxVector::element(((v).clone()).bind_lvalue(), 2_usize).read()) == 6));
    assert!(((CxxVector::back(((v).clone()).bind_lvalue()).read()) == 20));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 0_usize).read()) == 4));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 1_usize).read()) == 5));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 2_usize).read()) == 6));
    assert!(((CxxVector::element((v3.as_pointer()).bind_lvalue(), 0_usize).read()) == 7));
    assert!(((CxxVector::element((v3.as_pointer()).bind_lvalue(), 1_usize).read()) == 13));
    ({
        let __tmp_4: Value<i32> = Rc::new(RefCell::new(20));
        CxxVector::push_back_rvalue(
            ((v).clone()).bind_lvalue(),
            (__tmp_4.as_pointer()).bind_rvalue(),
        )
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>);
        move_constructed(&__v.as_pointer())
    }));
    let v2: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>);
        move_constructed(&__v.as_pointer())
    }));
    ({
        let __tmp_5: Value<i32> = Rc::new(RefCell::new(4));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_5.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_6: Value<i32> = Rc::new(RefCell::new(5));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_6.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_7: Value<i32> = Rc::new(RefCell::new(6));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_7.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_8: Value<i32> = Rc::new(RefCell::new(8));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind_lvalue(),
            (__tmp_8.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_9: Value<i32> = Rc::new(RefCell::new(9));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind_lvalue(),
            (__tmp_9.as_pointer()).bind_rvalue(),
        )
    });
    ({
        fn_0(v.as_pointer(), {
            object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
                CopyConstructible::copy_constructor(__this, (v2.as_pointer()).bind_lvalue_const())
            });
            move_constructed(&__v.as_pointer())
        })
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
