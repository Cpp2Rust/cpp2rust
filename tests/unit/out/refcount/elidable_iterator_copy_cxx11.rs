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
    let v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(4));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_0.as_pointer())
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(7));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_1.as_pointer())
    });
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
        ({
            let __tmp_2: Value<i32> = Rc::new(RefCell::new(7));
            {
                let __it: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(v.decay().begin()));
                let __last: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(v.decay().end()));
                while ConvertibleTo::<bool>::convert_value(
                    <RandomAccessIterator<i32> as WeaklyEqualityComparableWith>::not_equal(
                        LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__it.as_pointer()),
                        LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(__last.as_pointer()),
                    ),
                ) && !ConvertibleTo::<bool>::convert_value(
                    <i32 as WeaklyEqualityComparableWith<i32>>::equal(
                        LvalueRef::<Const<i32>>::bind(__it.borrow().iter_deref()),
                        LvalueRef::<Const<i32>>::bind(__tmp_2.as_pointer().clone()),
                    ),
                ) {
                    __it.borrow_mut().iter_inc();
                }
                __it.borrow().clone()
            }
        }),
    ));
    assert!(
        match (Rc::new(RefCell::new(v.decay().end())).as_pointer(),) {
            (__tmp_3,) => {
                ConvertibleTo::<bool>::convert_value(WeaklyEqualityComparableWith::not_equal(
                    LvalueRef::<Const<RandomAccessIterator<i32>>>::bind(it.as_pointer()),
                    LvalueRef::<Const<RandomAccessIterator<i32>>>::bind((__tmp_3).clone()),
                ))
            }
        }
    );
    assert!(((({ (*it.borrow()).iter_deref() }).read()) == 7));
    {
        let mut __tmp_4 = { v.decay().begin() };
        let __n = v.decay().end().iter_distance(&__tmp_4);
        let __random = std::hash::RandomState::new();
        for __i in (1..__n).rev() {
            let __j =
                (std::hash::BuildHasher::hash_one(&__random, __i) % (__i + 1) as u64) as isize;
            Swappable::swap(__tmp_4.iter_at(__i), __tmp_4.iter_at(__j));
        }
    };
    {
        let mut __tmp_5 = { v.decay().begin() };
        let __n = v.decay().end().iter_distance(&__tmp_5);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_5.iter_at(__x), &__tmp_5.iter_at(__y)));
        reorder(__order, |__i| __tmp_5.iter_at(__i));
    };
    assert!(({ (*v.borrow())[0_usize] } == 4) && ({ (*v.borrow())[1_usize] } == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
