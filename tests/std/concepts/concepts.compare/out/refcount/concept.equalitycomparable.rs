extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static not_equal_calls_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct p1_3_not_equal_Meters {
    #[offset(0)]
    pub value: i32,
}
pub fn test_1() {
    let three: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 3 }));
    let also_three: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 3 }));
    let four: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 4 }));
    assert!(
        ({ WeaklyEqualityComparableWith::equal(three.as_pointer(), also_three.as_pointer(),) })
    );
    assert!(
        !({
            WeaklyEqualityComparableWith::not_equal(three.as_pointer(), also_three.as_pointer())
        })
    );
    assert!(({ WeaklyEqualityComparableWith::not_equal(three.as_pointer(), four.as_pointer(),) }));
    assert!((not_equal_calls_0.with(|rc| *rc.borrow()) == 2));
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct p1_2_reversed_operands_Meters {
    #[offset(0)]
    pub value: i32,
}
pub fn test_2() {
    let three: Value<p1_2_reversed_operands_Meters> =
        Rc::new(RefCell::new(p1_2_reversed_operands_Meters { value: 3 }));
    assert!(
        ({
            let _other: Value<i32> = Rc::new(RefCell::new(3));
            WeaklyEqualityComparableWith::equal(three.as_pointer(), _other.as_pointer())
        })
    );
    assert!(
        ({
            let _other: Value<i32> = Rc::new(RefCell::new(3));
            WeaklyEqualityComparableWith::equal(three.as_pointer(), _other.as_pointer())
        })
    );
    assert!(
        !({
            let _other: Value<i32> = Rc::new(RefCell::new(4));
            WeaklyEqualityComparableWith::equal(three.as_pointer(), _other.as_pointer())
        })
    );
    assert!(
        !({
            let _other: Value<i32> = Rc::new(RefCell::new(4));
            WeaklyEqualityComparableWith::equal(three.as_pointer(), _other.as_pointer())
        })
    );
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct p1_different_types_Meters {
    #[offset(0)]
    pub value: i32,
}
pub fn test_3() {
    let lengths: Value<Vec<p1_different_types_Meters>> = Rc::new(RefCell::new(Vec::from([
        p1_different_types_Meters { value: 1 },
        p1_different_types_Meters { value: 2 },
        p1_different_types_Meters { value: 3 },
    ])));
    let found: Value<RandomAccessIterator<p1_different_types_Meters>> = Rc::new(RefCell::new(
        ({
            let __tmp_0: Value<i32> = Rc::new(RefCell::new(2));
            {
                let __it: Value<RandomAccessIterator<p1_different_types_Meters>> =
                    Rc::new(RefCell::new(lengths.decay().begin()));
                let __last: Value<RandomAccessIterator<p1_different_types_Meters>> =
                    Rc::new(RefCell::new(lengths.decay().end()));
                while <RandomAccessIterator<p1_different_types_Meters>>::not_equal(
                    __it.as_pointer(),
                    __last.as_pointer(),
                ) && !WeaklyEqualityComparableWith::equal(
                    __it.borrow().iter_deref(),
                    __tmp_0.as_pointer().clone(),
                ) {
                    __it.borrow_mut().iter_inc();
                }
                __it.borrow().clone()
            }
        }),
    ));
    assert!(WeaklyEqualityComparableWith::not_equal(
        found.as_pointer(),
        Rc::new(RefCell::new(lengths.decay().end())).as_pointer()
    ));
    assert!((({ (*found.borrow()).iter_deref() }).with(|__s| __s.value) == 2));
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_2: Value<i32> = Rc::new(RefCell::new(7));
                {
                    let __it: Value<RandomAccessIterator<p1_different_types_Meters>> =
                        Rc::new(RefCell::new(lengths.decay().begin()));
                    let __last: Value<RandomAccessIterator<p1_different_types_Meters>> =
                        Rc::new(RefCell::new(lengths.decay().end()));
                    while <RandomAccessIterator<p1_different_types_Meters>>::not_equal(
                        __it.as_pointer(),
                        __last.as_pointer(),
                    ) && !WeaklyEqualityComparableWith::equal(
                        __it.borrow().iter_deref(),
                        __tmp_2.as_pointer().clone(),
                    ) {
                        __it.borrow_mut().iter_inc();
                    }
                    __it.borrow().clone()
                }
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(lengths.decay().end())).as_pointer(),
    ) {
        (__tmp_1, __tmp_3) => {
            WeaklyEqualityComparableWith::equal((__tmp_1).clone(), (__tmp_3).clone())
        }
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    return 0;
}
impl WeaklyEqualityComparableWith for p1_3_not_equal_Meters {
    fn equal(this: Ptr<Self>, other: Ptr<p1_3_not_equal_Meters>) -> bool {
        return ({ this.with(|__s| __s.value) } == { other.with(|__s| __s.value) });
    }
    fn not_equal(this: Ptr<Self>, other: Ptr<p1_3_not_equal_Meters>) -> bool {
        (*not_equal_calls_0.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.value) } != { other.with(|__s| __s.value) });
    }
}
impl WeaklyEqualityComparableWith<i32> for p1_2_reversed_operands_Meters {
    fn equal(this: Ptr<Self>, other: Ptr<i32>) -> bool {
        return ({ this.with(|__s| __s.value) } == { (other.read()) });
    }
}
impl WeaklyEqualityComparableWith<i32> for p1_different_types_Meters {
    fn equal(this: Ptr<Self>, other: Ptr<i32>) -> bool {
        return ({ this.with(|__s| __s.value) } == { (other.read()) });
    }
}
impl WeaklyEqualityComparableWith<p1_2_reversed_operands_Meters> for i32 {
    fn equal(lhs: Ptr<Self>, rhs: Ptr<p1_2_reversed_operands_Meters>) -> bool {
        <p1_2_reversed_operands_Meters as WeaklyEqualityComparableWith<i32>>::equal(rhs, lhs)
    }
}
impl WeaklyEqualityComparableWith<p1_different_types_Meters> for i32 {
    fn equal(lhs: Ptr<Self>, rhs: Ptr<p1_different_types_Meters>) -> bool {
        <p1_different_types_Meters as WeaklyEqualityComparableWith<i32>>::equal(rhs, lhs)
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = not_equal_calls_0.with(|_| ());
}
