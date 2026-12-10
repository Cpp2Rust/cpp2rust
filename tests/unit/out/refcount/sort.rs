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
    object!(v, CxxVector<i32>, |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    {
        temporary!(__tmp_0: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(10)));
                __tmp_0.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_1 = Rc::new(RefCell::new(1)));
                __tmp_1.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_2: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_2 = Rc::new(RefCell::new(9)));
                __tmp_2.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_3: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_3 = Rc::new(RefCell::new(2)));
                __tmp_3.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_4: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_4 = Rc::new(RefCell::new(8)));
                __tmp_4.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_5: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_5 = Rc::new(RefCell::new(3)));
                __tmp_5.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_6: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_6 = Rc::new(RefCell::new(7)));
                __tmp_6.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_7: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_7 = Rc::new(RefCell::new(4)));
                __tmp_7.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_8: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_8 = Rc::new(RefCell::new(5)));
                __tmp_8.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_9: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_9 = Rc::new(RefCell::new(6)));
                __tmp_9.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        let __first: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
            (v.as_pointer()).bind_lvalue(),
        )));
        let __last: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue())));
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
        __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
        reorder(__order, __at);
    };
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < (CxxVector::size((v.as_pointer()).bind_lvalue_const())).wrapping_sub(1_usize))
        {
            'for_body: {
                assert!(
                    ((CxxVector::element((v.as_pointer()).bind_lvalue(), (i as usize)).read())
                        < (CxxVector::element(
                            (v.as_pointer()).bind_lvalue(),
                            (((i).wrapping_add(1_u32)) as usize)
                        )
                        .read()))
                );
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
