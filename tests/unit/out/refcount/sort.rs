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
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(10));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_0.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_1.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(9));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_2.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_3.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_4: Value<i32> = Rc::new(RefCell::new(8));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_4.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_5: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_5.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_6: Value<i32> = Rc::new(RefCell::new(7));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_6.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_7: Value<i32> = Rc::new(RefCell::new(4));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_7.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_8: Value<i32> = Rc::new(RefCell::new(5));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_8.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_9: Value<i32> = Rc::new(RefCell::new(6));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_9.as_pointer()).bind_rvalue(),
        )
    });
    {
        let __first: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
            (v.as_pointer()).bind_lvalue(),
        )));
        let __last: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue())));
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            __last.as_pointer().bind_lvalue_const(),
            __first.as_pointer().bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&__distance.as_pointer());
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
        let i: Value<u32> = Rc::new(RefCell::new(0_u32));
        'loop_: while (((*i.borrow()) as usize)
            < (CxxVector::size((v.as_pointer()).bind_lvalue_const())).wrapping_sub(1_usize))
        {
            'for_body: {
                assert!(
                    ((CxxVector::element(
                        (v.as_pointer()).bind_lvalue(),
                        ({ ((*i.borrow()) as usize) })
                    )
                    .read())
                        < (CxxVector::element(
                            (v.as_pointer()).bind_lvalue(),
                            ({ (((*i.borrow()).wrapping_add(1_u32)) as usize) })
                        )
                        .read()))
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
