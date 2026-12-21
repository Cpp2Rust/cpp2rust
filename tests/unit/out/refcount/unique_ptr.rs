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
        field!(this, ptr)
            .write(field!(_a0, ptr).with_mut(|__v: &mut Option<Value<i32>>| __v.take()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, ptr).write(None);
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
    let x1: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<i32>>::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new(0))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_x1 = std::mem::DropGuard::new(x1.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let x2: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<i32>>::bind(temporary!(
                    __tmp_1 = Rc::new(RefCell::new(0))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_x2 = std::mem::DropGuard::new(x2.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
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
        (__tmp_2,) => __tmp_2.with_mut(|__b0| {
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
    let x3: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<i32>>::bind(temporary!(
                    __tmp_3 = Rc::new(RefCell::new(10))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_x3 = std::mem::DropGuard::new(x3.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let x4: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<i32>>::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new(20))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_x4 = std::mem::DropGuard::new(x4.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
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
    let pair: Value<Option<Value<Pair>>> = Rc::new(RefCell::new({
        temporary!(__tmp_5: Value<Pair > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <Pair as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<Pair>>::bind(temporary!(
                    __tmp_5 = Rc::new(RefCell::new(Pair {
                        x: (raw_ptr2.read()),
                        y: 5,
                    }))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_pair = std::mem::DropGuard::new(pair.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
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
    let x: Value<Option<Value<SafePointer>>> = Rc::new(RefCell::new(
        safe_ptr.with_mut(|__v: &mut Option<Value<SafePointer>>| __v.take()),
    ));
    let _dtor_x = std::mem::DropGuard::new(x.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let p: Value<Option<Value<Pair>>> =
        Rc::new(RefCell::new((Ptr::alloc(<Pair>::default())).to_owned_opt()));
    let _dtor_p = std::mem::DropGuard::new(p.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    return (((({ (*x.borrow()).as_pointer() }).with(|__s| (__s).ptr.clone()))
        .as_pointer()
        .read())
        + ({ (*p.borrow()).as_pointer() }).with(|__s| __s.x));
}
pub fn RndStuff_2() {
    let x1: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(None));
    let _dtor_x1 = std::mem::DropGuard::new(x1.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let x2: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(
        (Ptr::alloc_array((0..100_usize).map(|_| 0_i32).collect::<Box<[i32]>>())).to_owned_opt(),
    ));
    let _dtor_x2 = std::mem::DropGuard::new(x2.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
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
    let x3: Value<Option<Value<Box<[Pair]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..(10_usize))
            .map(|_| <Pair>::default())
            .collect::<Box<[_]>>(),
    )))));
    let _dtor_x3 = std::mem::DropGuard::new(x3.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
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
    let v: Value<Option<Value<Box<[Vec<i8>]>>>> = Rc::new(RefCell::new(Some(Rc::new(
        RefCell::new((0..(2_usize)).map(|_| vec![0]).collect::<Box<[_]>>()),
    ))));
    let _dtor_v = std::mem::DropGuard::new(v.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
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
    let x: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<i32>>::bind(temporary!(
                    __tmp_6 = Rc::new(RefCell::new(0))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_x = std::mem::DropGuard::new(x.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let safe_ptr: Value<Option<Value<SafePointer>>> = Rc::new(RefCell::new({
        temporary!(__tmp_7: Value<SafePointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<SafePointer> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <SafePointer as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<SafePointer>>::bind(temporary!(
                    __tmp_7 = Rc::new(RefCell::new(SafePointer {
                        ptr: (*x.borrow_mut()).take(),
                    }))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_safe_ptr = std::mem::DropGuard::new(safe_ptr.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({ DoStuffWithSafePointer_0(LvalueRef::bind(safe_ptr.as_pointer())) });
    {
        temporary!(__tmp_8: Value<Option<Value<SafePointer>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_8 = Rc::new(RefCell::new((*safe_ptr.borrow_mut()).take())));
                Consume_1(ParameterObject::bind(__tmp_8.as_pointer()))
            }) == 60)
        )
    };
    let p: Value<Option<Value<i32>>> = Rc::new(RefCell::new((Ptr::alloc(1)).to_owned_opt()));
    let _dtor_p = std::mem::DropGuard::new(p.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    (p.as_pointer()).write((Ptr::alloc(2)).to_owned_opt());
    assert!(((({ (*p.borrow()).as_pointer() }).read()) == 2));
    (p.as_pointer()).write(None);
    assert!(({ (*p.borrow()).is_none() }));
    ({ unique_ptr_that_wraps_container_3() });
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for i32 {
    fn construct_from(p: Ptr<i32>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<i32>();
            (__p.clone()).write((args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for Pair {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            (__p.clone()).write(args.read());
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for SafePointer {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            SafePointer::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl Constructor<()> for Pair {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}
