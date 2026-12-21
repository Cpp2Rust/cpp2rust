extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn receiver_0(
    mut m: Ptr<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>>,
    mut v: Ptr<CxxVector<i32>>,
    mut calls: Ptr<i32>,
) -> Ptr<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>> {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    CxxVector::element(((v).clone()).bind_lvalue(), (2_usize)).write(9);
    return m;
}
pub fn hint_1(
    __return: Ptr<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>>,
    mut m: Ptr<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>>,
    mut v: Ptr<CxxVector<i32>>,
    mut calls: Ptr<i32>,
) {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    CxxVector::element(((v).clone()).bind_lvalue(), (2_usize)).write(7);
    (__return.clone())
        .write((m).with(|__m: &Map<i32, (Value<i32>, Value<CxxVector<i32>>)>| __m.end()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let mut select_receiver: i32 = 1;
        'loop_: while (select_receiver >= 0) {
            'for_body: {
                let m: Value<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>> =
                    Rc::new(RefCell::new(Map::new()));
                let _dtor_m = std::mem::DropGuard::new(m.clone(), |__p| {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
                });
                object!(v, (CxxVector<i32>), |v| Constructor::construct(
                    (v.clone()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
                        3
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                ));
                let a: Value<i32> = Rc::new(RefCell::new(0));
                let b: Value<i32> = Rc::new(RefCell::new(0));
                if (select_receiver != 0) {
                    {
                        temporary!(__tmp_2: Value<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_1: Value<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __v: Value<
                                BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>,
                            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                let mut __tmp_0 = {
                                    ({
                                        receiver_0(
                                            (m.as_pointer()),
                                            (v.as_pointer()),
                                            (a.as_pointer()),
                                        )
                                    })
                                };
                                let _ = (temporary!(
                                    __tmp_1,
                                    Constructor::construct(
                                        (__tmp_1.as_pointer()),
                                        ((temporary!(
                                            __tmp_2,
                                            ({
                                                hint_1(
                                                    __tmp_2.as_pointer(),
                                                    (m.as_pointer()),
                                                    (v.as_pointer()),
                                                    (b.as_pointer()),
                                                )
                                            })
                                        ))
                                        .bind_lvalue_const(),)
                                    )
                                ))
                                .bind_parameter_object();
                                let __entry = map_emplace_constructed::<
                                    (Value<i32>, Value<CxxVector<i32>>),
                                    CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>,
                                    OrphanRuleMarker,
                                    _,
                                >((
                                    <RvalueRef<i32>>::bind(temporary!(
                                        __tmp_3 = Rc::new(RefCell::new(1))
                                    )),
                                    <LvalueRef<CxxVector<i32>>>::bind(v.as_pointer()),
                                ));
                                (__v.as_pointer()).write(
                                    Map::emplace(
                                        ((__tmp_0).clone()).bind_lvalue().as_pointer(),
                                        &__entry.0.as_pointer(),
                                        || __entry,
                                    )
                                    .0,
                                )
                            };
                        }
                    };
                } else {
                    {
                        temporary!(__tmp_5: Value<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_4: Value<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __v: Value<
                                BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>,
                            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                let _ = (temporary!(
                                    __tmp_4,
                                    Constructor::construct(
                                        (__tmp_4.as_pointer()),
                                        ((temporary!(
                                            __tmp_5,
                                            ({
                                                hint_1(
                                                    __tmp_5.as_pointer(),
                                                    (m.as_pointer()),
                                                    (v.as_pointer()),
                                                    (b.as_pointer()),
                                                )
                                            })
                                        ))
                                        .bind_lvalue_const(),)
                                    )
                                ))
                                .bind_parameter_object();
                                let __entry = map_emplace_constructed::<
                                    (Value<i32>, Value<CxxVector<i32>>),
                                    CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>,
                                    OrphanRuleMarker,
                                    _,
                                >((
                                    <RvalueRef<i32>>::bind(temporary!(
                                        __tmp_6 = Rc::new(RefCell::new(1))
                                    )),
                                    <LvalueRef<CxxVector<i32>>>::bind(v.as_pointer()),
                                ));
                                (__v.as_pointer()).write(
                                    Map::emplace(
                                        (m.as_pointer()).bind_lvalue().as_pointer(),
                                        &__entry.0.as_pointer(),
                                        || __entry,
                                    )
                                    .0,
                                )
                            };
                        }
                    };
                }
                let inserted: Ptr<CxxVector<i32>> = (*m.borrow())
                    .get(&((Rc::new(RefCell::new(1))).as_pointer()))
                    .expect("out of range!")
                    .borrow()
                    .1
                    .as_pointer();
                printf!(
                    b"receiver=%d hint=%d source=%d inserted=%d\n",
                    (*a.borrow()),
                    (*b.borrow()),
                    (CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).read()),
                    (CxxVector::element_const(((inserted).clone()).bind_lvalue_const(), (2_usize))
                        .read())
                );
            }
            select_receiver.prefix_dec();
        }
    }
    0
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>,
        (RvalueRef<i32>, LvalueRef<CxxVector<i32>>),
        OrphanRuleMarker,
    > for (Value<i32>, Value<CxxVector<i32>>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>,
        p: Ptr<(Value<i32>, Value<CxxVector<i32>>)>,
        __args: (RvalueRef<i32>, LvalueRef<CxxVector<i32>>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<CxxVector<i32>>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new((cpp_move!(args_2)))),
                Rc::new(RefCell::new(({ (*args_3.upgrade().deref()).clone() }))),
            ));
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
