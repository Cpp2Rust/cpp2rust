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
    let v: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(4));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_0.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(7));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_1.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
        ({
            let __tmp_2: Value<i32> = Rc::new(RefCell::new(7));
            {
                let __it: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(CxxVector::begin(
                        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                    )));
                let __last: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(CxxVector::end(
                        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                    )));
                while <RandomAccessIterator<i32> as NotEqualComparable>::is_not_equal(
                    __it.as_pointer().bind(),
                    __last.as_pointer().bind(),
                ) && !<i32 as Cpp17EqualityComparable<i32>>::is_equal(
                    __it.borrow().iter_deref().bind(),
                    __tmp_2.as_pointer().clone().bind(),
                ) {
                    __it.borrow_mut().iter_inc();
                }
                __it.borrow().clone()
            }
        }),
    ));
    assert!(match (Rc::new(RefCell::new(CxxVector::end(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
    )))
    .as_pointer(),)
    {
        (__tmp_3,) => {
            NotEqualComparable::is_not_equal(
                (it.as_pointer()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
                ((__tmp_3).clone()).bind::<LvalueRef<Const<RandomAccessIterator<i32>>>>(),
            )
        }
    });
    assert!(((({ (*it.borrow()).iter_deref() }).read()) == 7));
    {
        let mut __tmp_4 = {
            CxxVector::begin(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            )
        };
        let __n = CxxVector::end(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        )
        .iter_distance(&__tmp_4);
        let __random = std::hash::RandomState::new();
        for __i in (1..__n).rev() {
            let __j =
                (std::hash::BuildHasher::hash_one(&__random, __i) % (__i + 1) as u64) as isize;
            <i32 as Swappable>::swap(
                LvalueRef::bind(__tmp_4.iter_at(__i)),
                LvalueRef::bind(__tmp_4.iter_at(__j)),
            );
        }
    };
    {
        let mut __tmp_5 = {
            CxxVector::begin(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            )
        };
        let __n = CxxVector::end(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        )
        .iter_distance(&__tmp_5);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_5.iter_at(__x), &__tmp_5.iter_at(__y)));
        reorder(__order, |__i| __tmp_5.iter_at(__i));
    };
    assert!(
        ((CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 4)
            && ((CxxVector::element(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                1_usize
            )
            .read())
                == 7)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
