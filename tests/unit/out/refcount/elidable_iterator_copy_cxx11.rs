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
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(4));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_0.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(7));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_1.as_pointer()).bind_rvalue(),
        )
    });
    object!(it, RandomAccessIterator<i32>, |it| {
        let __tmp_2: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_3: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            let __tmp_4: Value<i32> = Rc::new(RefCell::new(7));
            {
                let __it = ({
                    (__tmp_2.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                    __tmp_2.as_pointer()
                })
                .bind_parameter_object();
                let __last = ({
                    (__tmp_3.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                    __tmp_3.as_pointer()
                })
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .bind_lvalue_const(),
                    __tmp_4.as_pointer().clone().bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor((it.clone()), __it.as_pointer().bind_rvalue());
            }
        })
    });
    {
        let __tmp_6: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match ({
            (__tmp_6.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
            __tmp_6.as_pointer()
        },)
        {
            (__tmp_5,) => {
                NotEqualComparable::is_not_equal(
                    (it.as_pointer()).bind_lvalue_const(),
                    ((__tmp_5).clone()).bind_lvalue_const(),
                )
            }
        })
    };
    assert!(
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .read())
            == 7)
    );
    {
        let __tmp_7: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_8: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __first = ({
                (__tmp_7.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                __tmp_7.as_pointer()
            })
            .bind_parameter_object();
            let __last = ({
                (__tmp_8.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                __tmp_8.as_pointer()
            })
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> LvalueRef<i32> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
            };
            let __random = std::hash::RandomState::new();
            for __i in (1..__n).rev() {
                let __j =
                    (std::hash::BuildHasher::hash_one(&__random, __i) % (__i + 1) as u64) as isize;
                Swappable::swap(__at(__i), __at(__j));
            }
        }
    };
    {
        let __tmp_9: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_10: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __first = ({
                (__tmp_9.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                __tmp_9.as_pointer()
            })
            .bind_parameter_object();
            let __last = ({
                (__tmp_10.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                __tmp_10.as_pointer()
            })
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
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 4)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) == 7)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
