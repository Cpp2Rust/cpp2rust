extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Conversions)]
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
        while <Ptr<i32> as NotEqualComparable>::is_not_equal(
            __first.as_pointer().bind(),
            __last.as_pointer().bind(),
        ) {
            object!(__value, i32, |__this| ConvertibleTo::convert(
                LvalueRef::<i32>::bind(__first.borrow().iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(__out.iter_deref(), __value.as_pointer().bind());
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    let widened: Value<CxxVector<i64, CxxStdAllocator<i64>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i64 , CxxStdAllocator<i64 > >, |__this| Constructor::constructor( __this, (3_usize , (Rc::new(RefCell::new(0_i64 )).as_pointer()).bind::<LvalueRef<Const<i64 >>>()) ));
        move_constructed(&__v.as_pointer())
    }));
    {
        let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay().offset((3) as isize)));
        let mut __out = CxxVector::begin(
            (widened.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
        );
        while <Ptr<i32> as NotEqualComparable>::is_not_equal(
            __first.as_pointer().bind(),
            __last.as_pointer().bind(),
        ) {
            object!(__value, i64, |__this| ConvertibleTo::convert(
                LvalueRef::<i32>::bind(__first.borrow().iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(__out.iter_deref(), __value.as_pointer().bind());
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        ((CxxVector::element(
            (widened.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
            0_usize
        )
        .read())
            == 1_i64)
            && ((CxxVector::element(
                (widened.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
                2_usize
            )
            .read())
                == 3_i64)
    );
    let constructed: Value<CxxVector<Degrees, CxxStdAllocator<Degrees>>> = Rc::new(RefCell::new({
        let __tmp_0: Value<Degrees> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            object!(__v, CxxVector<Degrees , CxxStdAllocator<Degrees > >, |__this| Constructor::constructor( __this, (3_usize , ({ Degrees::constructor_1(__tmp_0.as_pointer(), 0 ) ; __tmp_0.as_pointer() }).bind::<LvalueRef<Const<Degrees >>>()) ));
            move_constructed(&__v.as_pointer())
        }
    }));
    {
        let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay().offset((3) as isize)));
        let mut __out = CxxVector::begin(
            (constructed.as_pointer())
                .bind::<LvalueRef<CxxVector<Degrees, CxxStdAllocator<Degrees>>>>(),
        );
        while <Ptr<i32> as NotEqualComparable>::is_not_equal(
            __first.as_pointer().bind(),
            __last.as_pointer().bind(),
        ) {
            object!(__value, Degrees, |__this| ConvertibleTo::convert(
                LvalueRef::<i32>::bind(__first.borrow().iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(__out.iter_deref(), __value.as_pointer().bind());
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        (CxxVector::element(
            (constructed.as_pointer())
                .bind::<LvalueRef<CxxVector<Degrees, CxxStdAllocator<Degrees>>>>(),
            0_usize
        )
        .with(|__s| __s.value)
            == 1)
            && (CxxVector::element(
                (constructed.as_pointer())
                    .bind::<LvalueRef<CxxVector<Degrees, CxxStdAllocator<Degrees>>>>(),
                2_usize
            )
            .with(|__s| __s.value)
                == 3)
    );
    let wide: Value<Box<[i64]>> = Rc::new(RefCell::new(Box::new([7_i64, 8_i64])));
    let floating: Value<CxxVector<f64, CxxStdAllocator<f64>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<f64 , CxxStdAllocator<f64 > >, |__this| Constructor::constructor( __this, (2_usize , (Rc::new(RefCell::new(0_f64 )).as_pointer()).bind::<LvalueRef<Const<f64 >>>()) ));
        move_constructed(&__v.as_pointer())
    }));
    {
        let __first: Value<Ptr<i64>> = Rc::new(RefCell::new(wide.decay()));
        let __last: Value<Ptr<i64>> = Rc::new(RefCell::new(wide.decay().offset((2) as isize)));
        let mut __out = CxxVector::begin(
            (floating.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
        );
        while <Ptr<i64> as NotEqualComparable>::is_not_equal(
            __first.as_pointer().bind(),
            __last.as_pointer().bind(),
        ) {
            object!(__value, f64, |__this| ConvertibleTo::convert(
                LvalueRef::<i64>::bind(__first.borrow().iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(__out.iter_deref(), __value.as_pointer().bind());
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        ((CxxVector::element(
            (floating.as_pointer()).bind::<LvalueRef<CxxVector<f64, CxxStdAllocator<f64>>>>(),
            1_usize
        )
        .read())
            == 8_f64)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
