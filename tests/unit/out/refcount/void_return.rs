extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn f1_0(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_0,
                CopyConstructible::copy_constructor(
                    (__tmp_0.as_pointer()),
                    ((first).clone()).bind_lvalue_const()
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_1,
                CopyConstructible::copy_constructor(
                    (__tmp_1.as_pointer()),
                    ((last).clone()).bind_lvalue_const()
                )
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<i32> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                ({
                    let __r: Value<
                        <RandomAccessIterator<i32> as Subscripting<isize>>::SubscriptingResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        };
        return;
    };
}
pub fn f1_1(mut first: Ptr<i32>, mut last: Ptr<i32>) {
    {
        temporary!(__tmp_2: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_2 = Rc::new(RefCell::new(first)))).bind_parameter_object();
            let __last =
                (temporary!(__tmp_3 = Rc::new(RefCell::new(last)))).bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<i32> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                ({
                    let __r: Value<<Ptr<i32> as Subscripting<isize>>::SubscriptingResult> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        };
        return;
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 3, 0, 2, 8, 7,])))).decay(),
            6
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4,
                (__tmp_4.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
            );
            temporary!(
                __tmp_5,
                (__tmp_5.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
            );
            f1_0(
                ParameterObject::bind(__tmp_4.as_pointer()),
                ParameterObject::bind(__tmp_5.as_pointer()),
            )
        })
    };
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    ({ f1_1(a.decay(), a.decay().offset((2) as isize)) });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
