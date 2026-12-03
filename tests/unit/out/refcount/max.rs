extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static calls_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static xs_1: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2])));
);
pub fn size_of_2(mut i: i32) -> usize {
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return ((i * 3) as usize);
}
pub fn pick_3(mut i: i32) -> Ptr<i32> {
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return xs_1.with(|v| v.decay()).offset(i);
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    DefaultInitializable,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Default,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Bag {
    #[offset(0)]
    pub n: i32,
}
impl ConstructibleFrom<(i32,)> for Bag {
    fn constructor(this: Ptr<Self>, (mut n,): (i32,)) {
        field!(this, n).write(n);
    }
}
impl ConvertibleTo<Bag> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Bag {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Bag as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Bag> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Bag {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Bag as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Bag> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Bag {
    fn constructor(this: Ptr<Self>, (o,): (LvalueRef<Const<Bag>>,)) {
        let o = o.as_pointer();
        field!(this, n).write(o.with(|__s| __s.n));
        (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyConstructible for Bag {}
impl ConvertibleTo<Bag> for LvalueRef<Const<Bag>> {}
impl CppLess for Bag {
    fn less(a: Ptr<Self>, b: Ptr<Self>) -> bool {
        operator_lt_4(a.clone(), b.clone())
    }
}
pub fn operator_lt_4(a: Ptr<Bag>, b: Ptr<Bag>) -> bool {
    return ({ a.with(|__s| __s.n) } < { b.with(|__s| __s.n) });
}
pub fn make_5(__return: Ptr<Bag>, mut n: i32) {
    <Bag as ConstructibleFrom<(i32,)>>::constructor(__return.clone(), (n,));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x1: Value<i32> = Rc::new(RefCell::new(1));
    let x2: Value<i32> = Rc::new(RefCell::new(2));
    let x3: Value<i32> = Rc::new(RefCell::new(10));
    let x4: Value<i32> = Rc::new(RefCell::new(20));
    let mut p1: Ptr<i32> = (x1.as_pointer());
    let mut p2: Ptr<i32> = (x2.as_pointer());
    let mut r1: i32 = (if CppLess::less(x1.as_pointer().clone(), x2.as_pointer().clone()) {
        x2.as_pointer()
    } else {
        x1.as_pointer()
    }
    .read());
    let mut r2: i32 = (if CppLess::less(x4.as_pointer().clone(), x3.as_pointer().clone()) {
        x4.as_pointer()
    } else {
        x3.as_pointer()
    }
    .read());
    let mut r3: i32 = (if CppLess::less((p1).clone().clone(), x2.as_pointer().clone()) {
        x2.as_pointer()
    } else {
        (p1).clone()
    }
    .read());
    let mut r4: i32 = (if CppLess::less(x3.as_pointer().clone(), (p2).clone().clone()) {
        x3.as_pointer()
    } else {
        (p2).clone()
    }
    .read());
    let mut r5: i32 = {
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(30));
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(40));
        (if CppLess::less(__tmp_0.as_pointer().clone(), __tmp_1.as_pointer().clone()) {
            __tmp_1.as_pointer()
        } else {
            __tmp_0.as_pointer()
        }
        .read())
    };
    assert!((((((r1 + r2) + r3) + r4) + r5) == 56));
    let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 7, 7, 3])));
    let mut max: Ptr<i32> = {
        let __it: Value<Ptr<i32>> = Rc::new(RefCell::new(values.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(values.decay().offset((4) as isize)));
        let mut __best = __it.borrow().clone();
        if <Ptr<i32>>::not_equal(__it.as_pointer(), __last.as_pointer()) {
            __it.borrow_mut().iter_inc();
            while <Ptr<i32>>::not_equal(__it.as_pointer(), __last.as_pointer()) {
                if CppLess::less(__best.iter_deref(), __it.borrow().iter_deref()) {
                    __best = __it.borrow().clone();
                }
                __it.borrow_mut().iter_inc();
            }
        }
        __best
    };
    assert!(({ (max).clone() } == { values.decay().offset((1) as isize) }));
    assert!(
        ((match (({ pick_3(0,) }), ({ pick_3(1,) }),) {
            (__tmp_2, __tmp_3) => {
                if CppLess::less((__tmp_2).clone().clone(), (__tmp_3).clone().clone()) {
                    (__tmp_3).clone()
                } else {
                    (__tmp_2).clone()
                }
            }
        }
        .read())
            == 2)
            && (calls_0.with(|rc| *rc.borrow()) == 2)
    );
    assert!(
        ((match (({ pick_3(1,) }), ({ pick_3(0,) }),) {
            (__tmp_4, __tmp_5) => {
                if CppLess::less((__tmp_5).clone().clone(), (__tmp_4).clone().clone()) {
                    (__tmp_5).clone()
                } else {
                    (__tmp_4).clone()
                }
            }
        }
        .read())
            == 1)
            && (calls_0.with(|rc| *rc.borrow()) == 4)
    );
    calls_0.with(|rc| *rc.borrow_mut() = 0);
    assert!(
        ({
            let __tmp_7: Value<Bag> = Rc::new(RefCell::new(<Bag>::zero_init()));
            let __tmp_9: Value<Bag> = Rc::new(RefCell::new(<Bag>::zero_init()));
            (match (
                {
                    ({ make_5(Ptr::clone(&__tmp_7.as_pointer()), 1) });
                    __tmp_7.as_pointer()
                },
                {
                    ({ make_5(Ptr::clone(&__tmp_9.as_pointer()), 2) });
                    __tmp_9.as_pointer()
                },
            ) {
                (__tmp_6, __tmp_8) => {
                    if CppLess::less((__tmp_6).clone().clone(), (__tmp_8).clone().clone()) {
                        (__tmp_8).clone()
                    } else {
                        (__tmp_6).clone()
                    }
                }
            }
            .with(|__s| __s.n)
                == 2)
        }) && ({
            let __tmp_11: Value<Bag> = Rc::new(RefCell::new(<Bag>::zero_init()));
            let __tmp_13: Value<Bag> = Rc::new(RefCell::new(<Bag>::zero_init()));
            (match (
                {
                    ({ make_5(Ptr::clone(&__tmp_11.as_pointer()), 1) });
                    __tmp_11.as_pointer()
                },
                {
                    ({ make_5(Ptr::clone(&__tmp_13.as_pointer()), 2) });
                    __tmp_13.as_pointer()
                },
            ) {
                (__tmp_10, __tmp_12) => {
                    if CppLess::less((__tmp_12).clone().clone(), (__tmp_10).clone().clone()) {
                        (__tmp_12).clone()
                    } else {
                        (__tmp_10).clone()
                    }
                }
            }
            .with(|__s| __s.n)
                == 1)
        })
    );
    assert!((calls_0.with(|rc| *rc.borrow()) == 0));
    let mut largest: usize = 0_usize;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                largest = (({
                    let __tmp_15: Value<u64> = Rc::new(RefCell::new((largest as u64)));
                    (match (Rc::new(RefCell::new((({ size_of_2(i) }) as u64))).as_pointer(),) {
                        (__tmp_14,) => {
                            if CppLess::less(
                                __tmp_15.as_pointer().clone(),
                                (__tmp_14).clone().clone(),
                            ) {
                                (__tmp_14).clone()
                            } else {
                                __tmp_15.as_pointer()
                            }
                        }
                    }
                    .read())
                }) as usize);
            }
            i.prefix_inc();
        }
    }
    assert!((largest == 6_usize) && (calls_0.with(|rc| *rc.borrow()) == 3));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = calls_0.with(|_| ());
    let _ = xs_1.with(|_| ());
}
