extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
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
        while ConvertibleTo::<bool>::convert_value(
            <Ptr<i32> as WeaklyEqualityComparableWith>::not_equal(
                LvalueRef::<Const<Ptr<i32>>>::bind(__first.as_pointer()),
                LvalueRef::<Const<Ptr<i32>>>::bind(__last.as_pointer()),
            ),
        ) {
            object!(__value, i32, |__this| ConvertibleTo::convert(
                LvalueRef::<i32>::bind(__first.borrow().iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(
                __out.iter_deref(),
                RvalueRef::<i32>::bind(__value.as_pointer()),
            );
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    let widened: Value<Vec<i64>> = Rc::new(RefCell::new(
        (0..3_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(0_i64)).as_pointer().clone()))
            .collect(),
    ));
    {
        let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay().offset((3) as isize)));
        let mut __out = widened.decay().begin();
        while ConvertibleTo::<bool>::convert_value(
            <Ptr<i32> as WeaklyEqualityComparableWith>::not_equal(
                LvalueRef::<Const<Ptr<i32>>>::bind(__first.as_pointer()),
                LvalueRef::<Const<Ptr<i32>>>::bind(__last.as_pointer()),
            ),
        ) {
            object!(__value, i64, |__this| ConvertibleTo::convert(
                LvalueRef::<i32>::bind(__first.borrow().iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(
                __out.iter_deref(),
                RvalueRef::<i64>::bind(__value.as_pointer()),
            );
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        ({ (*widened.borrow())[0_usize] } == 1_i64) && ({ (*widened.borrow())[2_usize] } == 3_i64)
    );
    let constructed: Value<Vec<Degrees>> = Rc::new(RefCell::new({
        let __tmp_1: Value<Degrees> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            Degrees::constructor_1(__tmp_1.as_pointer(), 0);
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => (0..3_usize)
                .map(|_| copy_constructed((__tmp_0).clone().clone()))
                .collect(),
        }
    }));
    {
        let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay().offset((3) as isize)));
        let mut __out = constructed.decay().begin();
        while ConvertibleTo::<bool>::convert_value(
            <Ptr<i32> as WeaklyEqualityComparableWith>::not_equal(
                LvalueRef::<Const<Ptr<i32>>>::bind(__first.as_pointer()),
                LvalueRef::<Const<Ptr<i32>>>::bind(__last.as_pointer()),
            ),
        ) {
            object!(__value, Degrees, |__this| ConvertibleTo::convert(
                LvalueRef::<i32>::bind(__first.borrow().iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(
                __out.iter_deref(),
                RvalueRef::<Degrees>::bind(__value.as_pointer()),
            );
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        ({ { (*constructed.borrow())[0_usize] }.value } == 1)
            && ({ { (*constructed.borrow())[2_usize] }.value } == 3)
    );
    let wide: Value<Box<[i64]>> = Rc::new(RefCell::new(Box::new([7_i64, 8_i64])));
    let floating: Value<Vec<f64>> = Rc::new(RefCell::new(
        (0..2_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(0_f64)).as_pointer().clone()))
            .collect(),
    ));
    {
        let __first: Value<Ptr<i64>> = Rc::new(RefCell::new(wide.decay()));
        let __last: Value<Ptr<i64>> = Rc::new(RefCell::new(wide.decay().offset((2) as isize)));
        let mut __out = floating.decay().begin();
        while ConvertibleTo::<bool>::convert_value(
            <Ptr<i64> as WeaklyEqualityComparableWith>::not_equal(
                LvalueRef::<Const<Ptr<i64>>>::bind(__first.as_pointer()),
                LvalueRef::<Const<Ptr<i64>>>::bind(__last.as_pointer()),
            ),
        ) {
            object!(__value, f64, |__this| ConvertibleTo::convert(
                LvalueRef::<i64>::bind(__first.borrow().iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(
                __out.iter_deref(),
                RvalueRef::<f64>::bind(__value.as_pointer()),
            );
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(({ (*floating.borrow())[1_usize] } == 8_f64));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
