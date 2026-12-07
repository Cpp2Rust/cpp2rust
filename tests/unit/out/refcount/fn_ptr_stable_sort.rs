extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub value: i32,
}
pub fn Compare_0(a: Ptr<Item>, b: Ptr<Item>) -> bool {
    return ({ a.with(|__s| __s.key) } < { b.with(|__s| __s.key) });
}
pub fn CompareDesc_1(a: Ptr<Item>, b: Ptr<Item>) -> bool {
    return ({ a.with(|__s| __s.key) } > { b.with(|__s| __s.key) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<CxxVector<Item, CxxStdAllocator<Item>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Item , CxxStdAllocator<Item > >);
        move_constructed(&__v.as_pointer())
    }));
    ({
        let __tmp_0: Value<Item> = Rc::new(RefCell::new(Item { key: 3, value: 30 }));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
            (__tmp_0.as_pointer()).bind::<RvalueRef<Item>>(),
        )
    });
    ({
        let __tmp_1: Value<Item> = Rc::new(RefCell::new(Item { key: 1, value: 10 }));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
            (__tmp_1.as_pointer()).bind::<RvalueRef<Item>>(),
        )
    });
    ({
        let __tmp_2: Value<Item> = Rc::new(RefCell::new(Item { key: 2, value: 20 }));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
            (__tmp_2.as_pointer()).bind::<RvalueRef<Item>>(),
        )
    });
    {
        let mut __tmp_3 = {
            CxxVector::begin(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
            )
        };
        let __n = CxxVector::end(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
        )
        .iter_distance(&__tmp_3);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_3.iter_at(__x);
            let __b = __tmp_3.iter_at(__y);
            if Compare_0.call(__a.clone(), __b.clone()) {
                std::cmp::Ordering::Less
            } else if Compare_0.call(__b, __a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        reorder(__order, |__i| __tmp_3.iter_at(__i));
    };
    assert!(
        (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
            0_usize
        )
        .with(|__s| __s.key)
            == 1)
    );
    assert!(
        (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
            1_usize
        )
        .with(|__s| __s.key)
            == 2)
    );
    assert!(
        (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
            2_usize
        )
        .with(|__s| __s.key)
            == 3)
    );
    {
        let mut __tmp_4 = {
            CxxVector::begin(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
            )
        };
        let __n = CxxVector::end(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
        )
        .iter_distance(&__tmp_4);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_4.iter_at(__x);
            let __b = __tmp_4.iter_at(__y);
            if CompareDesc_1.call(__a.clone(), __b.clone()) {
                std::cmp::Ordering::Less
            } else if CompareDesc_1.call(__b, __a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        reorder(__order, |__i| __tmp_4.iter_at(__i));
    };
    assert!(
        (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
            0_usize
        )
        .with(|__s| __s.key)
            == 3)
    );
    assert!(
        (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
            1_usize
        )
        .with(|__s| __s.key)
            == 2)
    );
    assert!(
        (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
            2_usize
        )
        .with(|__s| __s.key)
            == 1)
    );
    assert!(
        ({
            (Compare_0)(
                CxxVector::element(
                    (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
                    2_usize,
                ),
                CxxVector::element(
                    (v.as_pointer()).bind::<LvalueRef<CxxVector<Item, CxxStdAllocator<Item>>>>(),
                    0_usize,
                ),
            )
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
