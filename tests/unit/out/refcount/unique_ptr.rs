extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct SafePointer {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Option<Value<i32>>,
}
impl SafePointer {
    pub fn inc(this: Ptr<Self>) {
        PrefixIncrement::prefix_increment(
            (this.with(|__s| __s.ptr.clone()).as_pointer()).bind_lvalue(),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, ptr).write(None);
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Pair {
    pub fn inc(this: Ptr<Self>, mut k: i32) {
        {
            field!(this, x).with_mut(|__v| *__v = *__v + k)
        };
        {
            field!(this, y).with_mut(|__v| *__v = *__v + k)
        };
    }
}
pub fn DoStuffWithSafePointer_0(safe_ptr: Ptr<Option<Value<SafePointer>>>) {
    let mut x1: Option<Value<i32>> = Some(Rc::new(RefCell::new(0)));
    let mut x2: Option<Value<i32>> = Some(Rc::new(RefCell::new(0)));
    x2.as_pointer().write(1);
    {
        x1 = x2.take();
    };
    let mut raw_ptr1: Ptr<i32> = (x1.as_pointer());
    PrefixIncrement::prefix_increment(((raw_ptr1).clone()).bind_lvalue());
    match (field_ptr!(
        ({ (*safe_ptr.upgrade().deref()).as_pointer() }),
        ptr
    ),)
    {
        (__tmp_0,) => __tmp_0.with_mut(|__b0| {
            (*__b0) = x1.take();
        }),
    };
    ({ SafePointer::inc(({ (*safe_ptr.upgrade().deref()).as_pointer() })) });
    ({ SafePointer::inc(({ (*safe_ptr.upgrade().deref()).as_pointer() })) });
    let mut x3: Option<Value<i32>> = Some(Rc::new(RefCell::new(10)));
    let mut x4: Option<Value<i32>> = Some(Rc::new(RefCell::new(20)));
    x3.as_pointer()
        .write(((x3.as_pointer().read()) + (x4.as_pointer().read())));
    {
        x4 = x3.take();
    };
    let mut raw_ptr2: Ptr<i32> = (x4.as_pointer());
    {
        raw_ptr2.with_mut(|__v| *__v = *__v + 1)
    };
    let mut pair: Option<Value<Pair>> = Some(Rc::new(RefCell::new(Pair {
        x: (raw_ptr2.read()),
        y: 5,
    })));
    ({ Pair::inc((pair.as_pointer()), 10) });
    ({ (*safe_ptr.upgrade().deref()).as_pointer() })
        .with(|__s| (__s).ptr.clone())
        .as_pointer()
        .write(
            ({
                ({
                    (({ (*safe_ptr.upgrade().deref()).as_pointer() })
                        .with(|__s| (__s).ptr.clone())
                        .as_pointer()
                        .read())
                } + { pair.as_pointer().with(|__s| (__s).x) })
            } + { pair.as_pointer().with(|__s| (__s).y) }),
        );
}
pub fn Consume_1(safe_ptr: ParameterObject<Option<Value<SafePointer>>>) -> i32 {
    let safe_ptr = safe_ptr.as_pointer();
    let mut x: Option<Value<SafePointer>> =
        safe_ptr.with_mut(|__v: &mut Option<Value<SafePointer>>| __v.take());
    let mut p: Option<Value<Pair>> = Ptr::alloc(<Pair>::default()).to_owned_opt();
    return ((x
        .as_pointer()
        .with(|__s| (__s).ptr.clone())
        .as_pointer()
        .read())
        + p.as_pointer().with(|__s| __s.x));
}
pub fn RndStuff_2() {
    let mut x1: Option<Value<Box<[i32]>>> = None;
    let x2: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(
        Ptr::alloc_array((0..100_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).to_owned_opt(),
    ));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 100) {
            'for_body: {
                ({
                    (*x2.borrow())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                })
                .write(1);
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    x2.as_pointer().write(
        Ptr::alloc_array((0..200_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).to_owned_opt(),
    );
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 200) {
            'for_body: {
                ({
                    (*x2.borrow())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                })
                .write(2);
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let mut p2: Ptr<i32> = ({ (*x2.borrow()).decay() });
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 200) {
            'for_body: {
                assert!(({ ((elem!(p2, (*i.borrow())).read()) == 2) }));
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let x3: Value<Option<Value<Box<[Pair]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..10_usize)
            .map(|_| <Pair>::default())
            .collect::<Box<[_]>>(),
    )))));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 10) {
            'for_body: {
                ({
                    (*x3.borrow())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                })
                .write(Pair { x: 1, y: 2 });
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let mut p3_0: Ptr<Pair> = ({ (*x3.borrow()).decay() });
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 10) {
            'for_body: {
                assert!(({ (elem!(p3_0, (*i.borrow())).with(|__s| __s.x) == 1) }));
                assert!(({ (elem!(p3_0, (*i.borrow())).with(|__s| __s.y) == 2) }));
                ({
                    Pair::inc(
                        ({
                            (*x3.borrow())
                                .decay()
                                .offset(({ ((*i.borrow()) as usize) }))
                        }),
                        10,
                    )
                });
                assert!(({ (elem!(p3_0, (*i.borrow())).with(|__s| __s.x) == 11) }));
                assert!(({ (elem!(p3_0, (*i.borrow())).with(|__s| __s.y) == 12) }));
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    x3.as_pointer().write(
        Ptr::alloc_array(
            (0..50_usize)
                .map(|_| <Pair>::default())
                .collect::<Box<[Pair]>>(),
        )
        .to_owned_opt(),
    );
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 50) {
            'for_body: {
                ({
                    (*x3.borrow())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                })
                .write(Pair {
                    x: -1_i32,
                    y: -2_i32,
                });
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let mut p3_1: Ptr<Pair> = ({ (*x3.borrow()).decay() });
    assert!(({ (p3_0).clone() } != { (p3_1).clone() }));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 50) {
            'for_body: {
                assert!(({ (elem!(p3_1, (*i.borrow())).with(|__s| __s.x) == -1_i32) }));
                assert!(({ (elem!(p3_1, (*i.borrow())).with(|__s| __s.y) == -2_i32) }));
                ({
                    Pair::inc(
                        ({
                            (*x3.borrow())
                                .decay()
                                .offset(({ ((*i.borrow()) as usize) }))
                        }),
                        -10_i32,
                    )
                });
                assert!(({ (elem!(p3_1, (*i.borrow())).with(|__s| __s.x) == -11_i32) }));
                assert!(({ (elem!(p3_1, (*i.borrow())).with(|__s| __s.y) == -12_i32) }));
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
}
pub fn unique_ptr_that_wraps_container_3() {
    let mut v: Option<Value<Box<[Vec<i8>]>>> = Some(Rc::new(RefCell::new(
        (0..2_usize).map(|_| vec![0]).collect::<Box<[_]>>(),
    )));
    assert!(({ (((*v.decay().offset(0_usize).upgrade().deref()).len() - 1) == 0_usize) }));
    assert!(({ (((*v.decay().offset(1_usize).upgrade().deref()).len() - 1) == 0_usize) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut x: Option<Value<i32>> = Some(Rc::new(RefCell::new(0)));
    let safe_ptr: Value<Option<Value<SafePointer>>> =
        Rc::new(RefCell::new(Some(Rc::new(RefCell::new(SafePointer {
            ptr: x.take(),
        })))));
    ({ DoStuffWithSafePointer_0(safe_ptr.as_pointer()) });
    assert!(
        ({
            (({
                let _safe_ptr: Value<Option<Value<SafePointer>>> =
                    Rc::new(RefCell::new((*safe_ptr.borrow_mut()).take()));
                Consume_1(ParameterObject::bind(_safe_ptr.as_pointer()))
            }) == 60)
        })
    );
    let p: Value<Option<Value<i32>>> = Rc::new(RefCell::new(Ptr::alloc(1).to_owned_opt()));
    p.as_pointer().write(Ptr::alloc(2).to_owned_opt());
    assert!(((({ (*p.borrow()).as_pointer() }).read()) == 2));
    p.as_pointer().write(None);
    assert!(({ (*p.borrow()).is_none() }));
    ({ unique_ptr_that_wraps_container_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
