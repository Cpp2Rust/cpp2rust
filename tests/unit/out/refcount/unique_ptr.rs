extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct SafePointer {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Option<Value<i32>>,
}
impl SafePointer {
    pub fn inc(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (this.with(|__s| __s.ptr.clone()))
            .as_pointer()
            .with_mut(|__v| {
                __v.prefix_inc();
            });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<SafePointer>) {
        let _a0 = _a0.as_pointer();
        (field_ptr!(this, ptr))
            .write(field!(_a0, ptr).with_mut(|__v: &mut Option<Value<i32>>| __v.take()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        (field_ptr!(this, ptr)).write(None);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Pair {
    pub fn inc(this: LvalueRef<Self>, mut k: i32) {
        let this = this.as_pointer();
        {
            field!(this, x).with_mut(|__v| *__v = *__v + k)
        };
        {
            field!(this, y).with_mut(|__v| *__v = *__v + k)
        };
    }
}
pub fn DoStuffWithSafePointer_0(safe_ptr: LvalueRef<Option<Value<SafePointer>>>) {
    let safe_ptr = safe_ptr.as_pointer();
    object!(x1, (Option<Value<i32>>), |x1| (x1.clone())
        .write(Some(Rc::new(RefCell::new(0)))));
    object!(x2, (Option<Value<i32>>), |x2| (x2.clone())
        .write(Some(Rc::new(RefCell::new(0)))));
    ({ (*x2.borrow()).as_pointer() }).write(1);
    {
        (*x1.borrow_mut()) = (*x2.borrow_mut()).take();
    };
    let mut raw_ptr1: Ptr<i32> = ({ (*x1.borrow()).as_pointer() });
    raw_ptr1.with_mut(|__v| {
        __v.prefix_inc();
    });
    match (field_ptr!(
        ({ (*safe_ptr.upgrade().deref()).as_pointer() }),
        ptr
    ),)
    {
        (__tmp_0,) => __tmp_0.with_mut(|__b0| {
            (*__b0) = (*x1.borrow_mut()).take();
        }),
    };
    ({
        SafePointer::inc(LvalueRef::bind(
            ({ (*safe_ptr.upgrade().deref()).as_pointer() }),
        ))
    });
    ({
        SafePointer::inc(LvalueRef::bind(
            ({ (*safe_ptr.upgrade().deref()).as_pointer() }),
        ))
    });
    object!(x3, (Option<Value<i32>>), |x3| (x3.clone())
        .write(Some(Rc::new(RefCell::new(10)))));
    object!(x4, (Option<Value<i32>>), |x4| (x4.clone())
        .write(Some(Rc::new(RefCell::new(20)))));
    ({ (*x3.borrow()).as_pointer() }).write(
        ((({ (*x3.borrow()).as_pointer() }).read()) + (({ (*x4.borrow()).as_pointer() }).read())),
    );
    {
        (*x4.borrow_mut()) = (*x3.borrow_mut()).take();
    };
    let mut raw_ptr2: Ptr<i32> = ({ (*x4.borrow()).as_pointer() });
    {
        raw_ptr2.with_mut(|__v| *__v = *__v + 1)
    };
    object!(pair, (Option<Value<Pair>>), |pair| (pair.clone()).write(
        Some(Rc::new(RefCell::new(Pair {
            x: (raw_ptr2.read()),
            y: 5,
        })))
    ));
    ({ Pair::inc(LvalueRef::bind(({ (*pair.borrow()).as_pointer() })), 10) });
    (({ (*safe_ptr.upgrade().deref()).as_pointer() }).with(|__s| (__s).ptr.clone()))
        .as_pointer()
        .write(
            ({
                ({
                    ((({ (*safe_ptr.upgrade().deref()).as_pointer() })
                        .with(|__s| (__s).ptr.clone()))
                    .as_pointer()
                    .read())
                } + { ({ (*pair.borrow()).as_pointer() }).with(|__s| (__s).x) })
            } + { ({ (*pair.borrow()).as_pointer() }).with(|__s| (__s).y) }),
        );
}
pub fn Consume_1(safe_ptr: ParameterObject<Option<Value<SafePointer>>>) -> i32 {
    let safe_ptr = safe_ptr.as_pointer();
    object!(x, (Option<Value<SafePointer>>), |x| (x.clone()).write(
        safe_ptr.with_mut(|__v: &mut Option<Value<SafePointer>>| __v.take())
    ));
    object!(p, (Option<Value<Pair>>), |p| (p.clone())
        .write((Ptr::alloc(<Pair>::default())).to_owned_opt()));
    return (((({ (*x.borrow()).as_pointer() }).with(|__s| (__s).ptr.clone()))
        .as_pointer()
        .read())
        + ({ (*p.borrow()).as_pointer() }).with(|__s| __s.x));
}
pub fn RndStuff_2() {
    object!(x1, (Option<Value<Box<[i32]>>>), |x1| (x1.clone())
        .write(None));
    object!(x2, (Option<Value<Box<[i32]>>>), |x2| (x2.clone()).write(
        (Ptr::alloc_array((0..100_usize).map(|_| 0_i32).collect::<Box<[i32]>>())).to_owned_opt()
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                ({ (*x2.borrow()).decay().offset((i as usize)) }).write(1);
            }
            i.prefix_inc();
        }
    }
    (x2.as_pointer()).write(
        (Ptr::alloc_array((0..200_usize).map(|_| 0_i32).collect::<Box<[i32]>>())).to_owned_opt(),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 200) {
            'for_body: {
                ({ (*x2.borrow()).decay().offset((i as usize)) }).write(2);
            }
            i.prefix_inc();
        }
    }
    let mut p2: Ptr<i32> = ({ (*x2.borrow()).decay() });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 200) {
            'for_body: {
                assert!(((elem!(p2, i).read()) == 2));
            }
            i.prefix_inc();
        }
    }
    object!(x3, (Option<Value<Box<[Pair]>>>), |x3| (x3.clone()).write(
        Some(Rc::new(RefCell::new(
            (0..(10_usize))
                .map(|_| <Pair>::default())
                .collect::<Box<[_]>>(),
        )))
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 10) {
            'for_body: {
                ({ (*x3.borrow()).decay().offset((i as usize)) }).write(Pair { x: 1, y: 2 });
            }
            i.prefix_inc();
        }
    }
    let mut p3_0: Ptr<Pair> = ({ (*x3.borrow()).decay() });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 10) {
            'for_body: {
                assert!((elem!(p3_0, i).with(|__s| __s.x) == 1));
                assert!((elem!(p3_0, i).with(|__s| __s.y) == 2));
                ({
                    Pair::inc(
                        LvalueRef::bind(({ (*x3.borrow()).decay().offset((i as usize)) })),
                        10,
                    )
                });
                assert!((elem!(p3_0, i).with(|__s| __s.x) == 11));
                assert!((elem!(p3_0, i).with(|__s| __s.y) == 12));
            }
            i.prefix_inc();
        }
    }
    (x3.as_pointer()).write(
        (Ptr::alloc_array(
            (0..50_usize)
                .map(|_| <Pair>::default())
                .collect::<Box<[Pair]>>(),
        ))
        .to_owned_opt(),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 50) {
            'for_body: {
                ({ (*x3.borrow()).decay().offset((i as usize)) }).write(Pair {
                    x: -1_i32,
                    y: -2_i32,
                });
            }
            i.prefix_inc();
        }
    }
    let mut p3_1: Ptr<Pair> = ({ (*x3.borrow()).decay() });
    assert!(({ (p3_0).clone() } != { (p3_1).clone() }));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 50) {
            'for_body: {
                assert!((elem!(p3_1, i).with(|__s| __s.x) == -1_i32));
                assert!((elem!(p3_1, i).with(|__s| __s.y) == -2_i32));
                ({
                    Pair::inc(
                        LvalueRef::bind(({ (*x3.borrow()).decay().offset((i as usize)) })),
                        -10_i32,
                    )
                });
                assert!((elem!(p3_1, i).with(|__s| __s.x) == -11_i32));
                assert!((elem!(p3_1, i).with(|__s| __s.y) == -12_i32));
            }
            i.prefix_inc();
        }
    }
}
pub fn unique_ptr_that_wraps_container_3() {
    object!(v, (Option<Value<Box<[Vec<i8>]>>>), |v| (v.clone()).write(
        Some(Rc::new(RefCell::new(
            (0..(2_usize)).map(|_| vec![0]).collect::<Box<[_]>>(),
        )))
    ));
    assert!(
        ({
            (((*({ (*v.borrow()).decay().offset((0_usize)) })
                .upgrade()
                .deref())
            .len()
                - 1)
                == 0_usize)
        })
    );
    assert!(
        ({
            (((*({ (*v.borrow()).decay().offset((1_usize)) })
                .upgrade()
                .deref())
            .len()
                - 1)
                == 0_usize)
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(x, (Option<Value<i32>>), |x| (x.clone())
        .write(Some(Rc::new(RefCell::new(0)))));
    object!(safe_ptr, (Option<Value<SafePointer>>), |safe_ptr| {
        (safe_ptr.clone()).write(Some(Rc::new(RefCell::new({
            let __v: Value<SafePointer> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                (field_ptr!(__v.as_pointer(), ptr)).write((*x.borrow_mut()).take());
            };
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }))))
    });
    ({ DoStuffWithSafePointer_0(LvalueRef::bind(safe_ptr.as_pointer())) });
    {
        temporary!(__tmp_1: Value<Option<Value<SafePointer>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_1,
                    (__tmp_1.as_pointer()).write((*safe_ptr.borrow_mut()).take())
                );
                Consume_1(ParameterObject::bind(__tmp_1.as_pointer()))
            }) == 60)
        )
    };
    object!(p, (Option<Value<i32>>), |p| (p.clone())
        .write((Ptr::alloc(1)).to_owned_opt()));
    (p.as_pointer()).write((Ptr::alloc(2)).to_owned_opt());
    assert!(((({ (*p.borrow()).as_pointer() }).read()) == 2));
    (p.as_pointer()).write(None);
    assert!(({ (*p.borrow()).is_none() }));
    ({ unique_ptr_that_wraps_container_3() });
    return 0;
}
impl Constructor<()> for Pair {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}
