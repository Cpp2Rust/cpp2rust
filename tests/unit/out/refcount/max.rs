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
    pub static xs_1: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
);
pub fn size_of_2(mut i: i32) -> usize {
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return ((i * 3) as usize);
}
pub fn pick_3(mut i: i32) -> LvalueRef<i32> {
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind(xs_1.with(|v| v.decay()).offset(i));
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Bag {
    #[offset(0)]
    pub n: i32,
}
impl Bag {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        field!(this, n).write(n);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Bag>>) {
        let o = o.const_cast();
        field!(this, n).write(o.with(|__s| __s.n));
        (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn operator_lt_4(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.n) } < { b.with(|__s| __s.n) });
}
pub fn make_5(__return: Ptr<Bag>, mut n: i32) {
    Bag::constructor_1(__return.clone(), n);
    return;
}
pub fn clamp_6(mut x: i32, mut lo: i32, mut hi: i32) -> i32 {
    return libcc2rs::min((libcc2rs::max((x), (lo))), (hi));
}
pub fn larger_7(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
    let a = a.const_cast();
    let b = b.const_cast();
    return LvalueRef::bind(
        (libcc2rs::max(
            ((a).clone()).bind_lvalue_const(),
            ((b).clone()).bind_lvalue_const(),
        ))
        .const_cast(),
    );
}
pub fn max_references_8() {
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    let r: Ptr<i32> = (libcc2rs::max(
        (a.as_pointer()).bind_lvalue_const(),
        (b.as_pointer()).bind_lvalue_const(),
    ))
    .const_cast();
    (*b.borrow_mut()) = 9;
    assert!(((r.read()) == 9));
    let mut p: Ptr<i32> = ((libcc2rs::min(
        (a.as_pointer()).bind_lvalue_const(),
        (b.as_pointer()).bind_lvalue_const(),
    ))
    .const_cast());
    (*a.borrow_mut()) = -4_i32;
    assert!(
        (((p.read()) == -4_i32)
            && ((({
                larger_7(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .const_cast())
                == (b.as_pointer())))
    );
    let mut i: i32 = 0;
    assert!(((libcc2rs::max((i.postfix_inc()), (5)) == 5) && (i == 1)));
}
thread_local!(
    pub static less_calls_9: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Reversed {
    #[offset(0)]
    pub n: i32,
}
impl Reversed {
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Reversed>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        (*less_calls_9.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.n) } > { o.with(|__s| __s.n) });
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Reversed>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ this.with(|__s| __s.n) } == { o.with(|__s| __s.n) });
    }
}
pub type Level = i32;
pub const Level_kLow: Level = 0;
pub const Level_kHigh: Level = 1;
pub fn max_arrays_10() {
    let a: Value<Box<[Reversed]>> = Rc::new(RefCell::new(Box::<[Reversed]>::from(
        ([Reversed { n: 1 }, Reversed { n: 2 }]),
    )));
    let b: Value<Box<[Reversed]>> = Rc::new(RefCell::new(Box::<[Reversed]>::from(
        ([Reversed { n: 1 }, Reversed { n: 3 }]),
    )));
    object!(largest, (Box<[Reversed]>), |largest| match ((libcc2rs::max(
        (a.as_pointer()).bind_lvalue_const(),
        (b.as_pointer()).bind_lvalue_const()
    ))
    .const_cast(),)
    {
        (__tmp_0,) => {
            {
                (largest.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
                let __p: Ptr<Reversed> = (largest.clone()).decay();
                for __i in 0..2 {
                    Constructor::construct(
                        __p.offset(__i),
                        ((__tmp_0.decay()).offset(__i).bind_lvalue_const(),),
                    );
                }
            }
        }
    });
    assert!(
        (({ { (*largest.borrow())[1_usize] }.n } == 2)
            && (less_calls_9.with(|rc| *rc.borrow()) == 4))
    );
    assert!(
        (elem!(
            (libcc2rs::min(
                (a.as_pointer()).bind_lvalue_const(),
                (b.as_pointer()).bind_lvalue_const()
            ))
            .const_cast()
            .decay(),
            1_usize
        )
        .with(|__s| __s.n)
            == 3)
    );
    let c: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from(([1, 5]))));
    let d: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from(([1, 7]))));
    assert!(
        (((elem!(
            (libcc2rs::max(
                (c.as_pointer()).bind_lvalue_const(),
                (d.as_pointer()).bind_lvalue_const()
            ))
            .const_cast()
            .decay(),
            1_usize
        )
        .read())
            == 7)
            && ((elem!(
                (libcc2rs::min(
                    (c.as_pointer()).bind_lvalue_const(),
                    (d.as_pointer()).bind_lvalue_const()
                ))
                .const_cast()
                .decay(),
                1_usize
            )
            .read())
                == 5))
    );
    assert!(
        ((((((LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )) && (LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))) && (!LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))) && (!LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))) && (NotEqualComparable::is_not_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))) && (!(Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))))
    );
    let e: Value<(Value<Reversed>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((Reversed { n: 1 }))),
        Rc::new(RefCell::new((1))),
    )));
    let f: Value<(Value<Reversed>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((Reversed { n: 2 }))),
        Rc::new(RefCell::new((0))),
    )));
    assert!(
        ((({
            (*(*(libcc2rs::max(
                (e.as_pointer()).bind_lvalue_const(),
                (f.as_pointer()).bind_lvalue_const(),
            ))
            .const_cast()
            .upgrade()
            .deref())
            .0
            .borrow())
            .n
        } == 1)
            && (LessThanComparable::is_less(
                (f.as_pointer()).bind_lvalue_const(),
                (e.as_pointer()).bind_lvalue_const()
            )))
            && (NotEqualComparable::is_not_equal(
                (e.as_pointer()).bind_lvalue_const(),
                (f.as_pointer()).bind_lvalue_const()
            )))
    );
    let low: Value<Level> = Rc::new(RefCell::new(Level_kLow));
    let high: Value<Level> = Rc::new(RefCell::new(Level_kHigh));
    assert!(
        (((libcc2rs::max(
            (low.as_pointer()).bind_lvalue_const(),
            (high.as_pointer()).bind_lvalue_const()
        ))
        .const_cast()
        .read())
            == Level_kHigh)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x1: Value<i32> = Rc::new(RefCell::new(1));
    let x2: Value<i32> = Rc::new(RefCell::new(2));
    let mut x3: i32 = 10;
    let mut x4: i32 = 20;
    let mut p1: Ptr<i32> = (x1.as_pointer());
    let mut p2: Ptr<i32> = (x2.as_pointer());
    let mut r1: i32 = libcc2rs::max(({ (*x1.borrow()) }), ({ (*x2.borrow()) }));
    let mut r2: i32 = libcc2rs::min((x3), (x4));
    let mut r3: i32 = libcc2rs::max((p1.read()), ({ (*x2.borrow()) }));
    let mut r4: i32 = libcc2rs::min((p2.read()), (x3));
    let mut r5: i32 = libcc2rs::max((30), (40));
    assert!((((((r1 + r2) + r3) + r4) + r5) == 56));
    let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 7, 7, 3])));
    object!(max, (Ptr<i32>), |max| {
        temporary!(__tmp_1: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(__tmp_1 = Rc::new(RefCell::new(values.decay()))))
                .bind_parameter_object();
            let __last =
                (temporary!(__tmp_2 = Rc::new(RefCell::new(values.decay().offset((4) as isize)))))
                    .bind_parameter_object();
            object!(__best, Ptr<i32>, |__this| Constructor::construct(
                __this,
                (__it.as_pointer().bind_lvalue_const(),)
            ));
            if NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    if LessThanComparable::is_less(
                        Indirection::indirection(__best.as_pointer().bind_lvalue_const()),
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    ) {
                        CopyAssignable::copy_assign(
                            __best.as_pointer().bind_lvalue(),
                            __it.as_pointer().bind_lvalue_const(),
                        );
                    }
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
            }
            Constructor::construct((max.clone()), (__best.as_pointer().bind_rvalue(),));
        }
    });
    assert!(({ ({ (*max.borrow()).clone() } == { values.decay().offset((1) as isize) }) }));
    assert!(
        ((libcc2rs::max(
            (({ pick_3(0,) }).as_pointer().read()),
            (({ pick_3(1,) }).as_pointer().read())
        ) == 2)
            && (calls_0.with(|rc| *rc.borrow()) == 2))
    );
    assert!(
        ((libcc2rs::min(
            (({ pick_3(1,) }).as_pointer().read()),
            (({ pick_3(0,) }).as_pointer().read())
        ) == 1)
            && (calls_0.with(|rc| *rc.borrow()) == 4))
    );
    calls_0.with(|rc| *rc.borrow_mut() = 0);
    {
        temporary!(__tmp_3: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((libcc2rs::max(
                (temporary!(__tmp_3, ({ make_5(__tmp_3.as_pointer(), 1,) }))).bind_lvalue_const(),
                (temporary!(__tmp_4, ({ make_5(__tmp_4.as_pointer(), 2,) }))).bind_lvalue_const()
            ))
            .const_cast()
            .with(|__s| __s.n)
                == 2)
                && ((libcc2rs::min(
                    (temporary!(__tmp_5, ({ make_5(__tmp_5.as_pointer(), 1,) })))
                        .bind_lvalue_const(),
                    (temporary!(__tmp_6, ({ make_5(__tmp_6.as_pointer(), 2,) })))
                        .bind_lvalue_const()
                ))
                .const_cast()
                .with(|__s| __s.n)
                    == 1))
        )
    };
    assert!((calls_0.with(|rc| *rc.borrow()) == 0));
    let mut largest: usize = 0_usize;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                largest = ((libcc2rs::max((largest as u64), (({ size_of_2(i) }) as u64))) as usize);
            }
            i.prefix_inc();
        }
    }
    assert!(((largest == 6_usize) && (calls_0.with(|rc| *rc.borrow()) == 3)));
    assert!(((({ clamp_6(7, 0, 5,) }) == 5) && (({ clamp_6(-3_i32, 0, 5,) }) == 0)));
    ({ max_references_8() });
    ({ max_arrays_10() });
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Reversed {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Reversed {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Bag {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_lt_4(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Reversed {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Reversed {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = calls_0.with(|_| ());
    let _ = xs_1.with(|_| ());
    let _ = less_calls_9.with(|_| ());
}
