extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct Degrees {
    #[offset(0)]
    pub value: i32,
}
impl Degrees {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
impl IsNothrowMoveConstructible for Degrees {
    type Type = TrueType;
}
impl IsCopyConstructible for Degrees {
    type Type = TrueType;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let input: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
    let output: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay().offset((3) as isize)));
        let mut __out = output.decay();
        while NotEqualComparable::is_not_equal(
            __first.as_pointer().bind_lvalue_const(),
            __last.as_pointer().bind_lvalue_const(),
        ) {
            {
                let (__lhs, __arg0) = (__out.iter_deref(), __first.borrow().iter_deref());
                __lhs.write((__arg0.read()));
            };
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    object!(widened, CxxVector<i64>, |widened| Constructor::constructor(
        (widened.clone()),
        (
            3_usize,
            (Rc::new(RefCell::new(0_i64)).as_pointer()).bind_lvalue_const()
        )
    ));
    {
        let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay().offset((3) as isize)));
        let mut __out = CxxVector::begin((widened.as_pointer()).bind_lvalue());
        while NotEqualComparable::is_not_equal(
            __first.as_pointer().bind_lvalue_const(),
            __last.as_pointer().bind_lvalue_const(),
        ) {
            {
                let (__lhs, __arg0) = (__out.iter_deref(), __first.borrow().iter_deref());
                __lhs.write(((__arg0.read()) as i64));
            };
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        ((CxxVector::element((widened.as_pointer()).bind_lvalue(), 0_usize).read()) == 1_i64)
            && ((CxxVector::element((widened.as_pointer()).bind_lvalue(), 2_usize).read())
                == 3_i64)
    );
    object!(constructed, CxxVector<Degrees>, |constructed| {
        let __tmp_0: Value<Degrees> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Constructor::constructor(
            (constructed.clone()),
            (
                3_usize,
                ({
                    Degrees::constructor_1(__tmp_0.as_pointer(), 0);
                    __tmp_0.as_pointer()
                })
                .bind_lvalue_const(),
            ),
        )
    });
    {
        let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay().offset((3) as isize)));
        let mut __out = CxxVector::begin((constructed.as_pointer()).bind_lvalue());
        while NotEqualComparable::is_not_equal(
            __first.as_pointer().bind_lvalue_const(),
            __last.as_pointer().bind_lvalue_const(),
        ) {
            {
                let (__lhs, __arg0) = (__out.iter_deref(), __first.borrow().iter_deref());
                let __rhs = {
                    let __v: Value<Degrees> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Degrees::constructor_1(__v.as_pointer(), (__arg0.read()));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                __lhs.write(__rhs);
            };
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        (CxxVector::element((constructed.as_pointer()).bind_lvalue(), 0_usize)
            .with(|__s| __s.value)
            == 1)
            && (CxxVector::element((constructed.as_pointer()).bind_lvalue(), 2_usize)
                .with(|__s| __s.value)
                == 3)
    );
    let wide: Value<Box<[i64]>> = Rc::new(RefCell::new(Box::new([7_i64, 8_i64])));
    object!(floating, CxxVector<f64>, |floating| {
        Constructor::constructor(
            (floating.clone()),
            (
                2_usize,
                (Rc::new(RefCell::new(0_f64)).as_pointer()).bind_lvalue_const(),
            ),
        )
    });
    {
        let __first: Value<Ptr<i64>> = Rc::new(RefCell::new(wide.decay()));
        let __last: Value<Ptr<i64>> = Rc::new(RefCell::new(wide.decay().offset((2) as isize)));
        let mut __out = CxxVector::begin((floating.as_pointer()).bind_lvalue());
        while NotEqualComparable::is_not_equal(
            __first.as_pointer().bind_lvalue_const(),
            __last.as_pointer().bind_lvalue_const(),
        ) {
            {
                let (__lhs, __arg0) = (__out.iter_deref(), __first.borrow().iter_deref());
                __lhs.write(((__arg0.read()) as f64));
            };
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(((CxxVector::element((floating.as_pointer()).bind_lvalue(), 1_usize).read()) == 8_f64));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
