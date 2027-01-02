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
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct((v), ()));
    CxxVector::push_back((&mut v), (10));
    CxxVector::push_back((&mut v), (1));
    CxxVector::push_back((&mut v), (9));
    CxxVector::push_back((&mut v), (2));
    CxxVector::push_back((&mut v), (8));
    CxxVector::push_back((&mut v), (3));
    CxxVector::push_back((&mut v), (7));
    CxxVector::push_back((&mut v), (4));
    CxxVector::push_back((&mut v), (5));
    CxxVector::push_back((&mut v), (6));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_0 = Rc::new(RefCell::new((v).begin())))).bind_parameter_object();
            let __last =
                (temporary!(__tmp_1 = Rc::new(RefCell::new((v).end())))).bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<i32> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((v).size()).wrapping_sub(1_usize)) {
            'for_body: {
                assert!(
                    (((v).element((i as usize)).read())
                        < ((v).element((((i).wrapping_add(1_u32)) as usize)).read()))
                );
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
