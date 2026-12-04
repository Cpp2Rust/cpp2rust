extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Swappable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3, LvalueRef<Const<Tracked >>)]
#[constructor(constructor_4, RvalueRef<Tracked >)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
}
impl Tracked {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_4(this: Ptr<Self>, o: RvalueRef<Tracked>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
    }
}
impl CopyAssignable for Tracked {
    fn copy_assign(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) -> Ptr<Tracked> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return (this).clone();
    }
}
impl MoveAssignable for Tracked {
    fn move_assign(this: Ptr<Self>, o: RvalueRef<Tracked>) -> Ptr<Tracked> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        return (this).clone();
    }
}
impl LessThanComparable for Tracked {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Tracked>>,
        __rhs: LvalueRef<Const<Tracked>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_lt_1((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<Tracked>>, __rhs: LvalueRef<Const<Tracked>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_1((__lhs).clone(), (__rhs).clone()) });
    }
}
impl Default for Tracked {
    fn default() -> Self {
        {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn operator_lt_1(a: Ptr<Tracked>, b: Ptr<Tracked>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn greater_2(a: Ptr<Tracked>, b: Ptr<Tracked>) -> bool {
    return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    DefaultInitializable,
    Memberwise,
    Swappable,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl MoveOnly {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
}
impl LessThanComparable for MoveOnly {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<MoveOnly>>,
        __rhs: LvalueRef<Const<MoveOnly>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_lt_3((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<MoveOnly>>, __rhs: LvalueRef<Const<MoveOnly>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_3((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn operator_lt_3(a: Ptr<MoveOnly>, b: Ptr<MoveOnly>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Swappable, Default,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct Bag {
    #[offset(0)]
    #[byte_size(24)]
    pub items: Vec<Tracked>,
}
impl Bag {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, items).write(Vec::new());
    }
}
impl Cpp17EqualityComparable for Bag {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Bag>>,
        __rhs: LvalueRef<Const<Bag>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_4((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Bag>>, __rhs: LvalueRef<Const<Bag>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_4((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Bag {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Bag>>,
        __rhs: LvalueRef<Const<Bag>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_lt_5((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<Bag>>, __rhs: LvalueRef<Const<Bag>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_5((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn operator_lt_5(a: Ptr<Bag>, b: Ptr<Bag>) -> bool {
    return ({ (*a.upgrade().deref()).items.len() } < { (*b.upgrade().deref()).items.len() });
}
pub fn operator_eq_4(a: Ptr<Bag>, b: Ptr<Bag>) -> bool {
    return ({ (*a.upgrade().deref()).items.len() } == { (*b.upgrade().deref()).items.len() });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let arr: Value<Box<[Tracked]>> = Rc::new(RefCell::new(Box::new([
        {
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        {
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        {
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 4);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        {
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        {
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 5);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    ])));
    {
        let mut __tmp_0 = { arr.decay() };
        let __n = arr.decay().offset((5) as isize).iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_0.iter_at(__x), &__tmp_0.iter_at(__y)));
        reorder(__order, |__i| __tmp_0.iter_at(__i));
    };
    assert!(
        (((({ (*arr.borrow())[(0) as usize].v } == 1)
            && ({ (*arr.borrow())[(1) as usize].v } == 1))
            && ({ (*arr.borrow())[(2) as usize].v } == 3))
            && ({ (*arr.borrow())[(3) as usize].v } == 4))
            && ({ (*arr.borrow())[(4) as usize].v } == 5)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let vec_: Value<Vec<Tracked>> = Rc::new(RefCell::new(Vec::new()));
    vec_.with_mut(|__b0| {
        if 4_usize > (*__b0).capacity() as usize {
            let len_0 = (*__b0).len();
            (*__b0).reserve_exact(4_usize - len_0 as usize);
        }
    });
    {
        let mut __tmp_1 = {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(__v.as_pointer(), 2);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*vec_.borrow_mut()).push(__tmp_1);
    };
    {
        let mut __tmp_2 = {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(__v.as_pointer(), 7);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*vec_.borrow_mut()).push(__tmp_2);
    };
    {
        let mut __tmp_3 = {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(__v.as_pointer(), 1);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*vec_.borrow_mut()).push(__tmp_3);
    };
    {
        let mut __tmp_4 = {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(__v.as_pointer(), 8);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*vec_.borrow_mut()).push(__tmp_4);
    };
    {
        let mut __tmp_5 = { vec_.decay().begin() };
        let __n = vec_.decay().end().iter_distance(&__tmp_5);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_5.iter_at(__x), &__tmp_5.iter_at(__y)));
        reorder(__order, |__i| __tmp_5.iter_at(__i));
    };
    assert!(
        ((({ (*vec_.borrow())[0_usize].v } == 1) && ({ (*vec_.borrow())[1_usize].v } == 2))
            && ({ (*vec_.borrow())[2_usize].v } == 7))
            && ({ (*vec_.borrow())[3_usize].v } == 8)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        let mut __tmp_6 = { vec_.decay().begin() };
        let __n = vec_.decay().end().iter_distance(&__tmp_6);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_6.iter_at(__x);
            let __b = __tmp_6.iter_at(__y);
            if greater_2.call(__a.clone(), __b.clone()) {
                std::cmp::Ordering::Less
            } else if greater_2.call(__b, __a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        reorder(__order, |__i| __tmp_6.iter_at(__i));
    };
    assert!(({ (*vec_.borrow())[0_usize].v } == 8) && ({ (*vec_.borrow())[3_usize].v } == 1));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        let mut __tmp_7 = { vec_.decay().begin() };
        let __n = vec_.decay().end().iter_distance(&__tmp_7);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_7.iter_at(__x);
            let __b = __tmp_7.iter_at(__y);
            if FnPtr::<fn(Ptr<Tracked>, Ptr<Tracked>) -> bool>::new(
                |a: Ptr<Tracked>, b: Ptr<Tracked>| -> bool {
                    {
                        return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
                    }
                },
            )
            .call(__a.clone(), __b.clone())
            {
                std::cmp::Ordering::Less
            } else if FnPtr::<fn(Ptr<Tracked>, Ptr<Tracked>) -> bool>::new(
                |a: Ptr<Tracked>, b: Ptr<Tracked>| -> bool {
                    {
                        return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
                    }
                },
            )
            .call(__b, __a)
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        reorder(__order, |__i| __tmp_7.iter_at(__i));
    };
    assert!(({ (*vec_.borrow())[0_usize].v } == 1) && ({ (*vec_.borrow())[3_usize].v } == 8));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        let mut __tmp_8 = { vec_.decay().begin().iter_add(1_isize) };
        let __n = vec_.decay().end().iter_distance(&__tmp_8);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_8.iter_at(__x);
            let __b = __tmp_8.iter_at(__y);
            if greater_2.call(__a.clone(), __b.clone()) {
                std::cmp::Ordering::Less
            } else if greater_2.call(__b, __a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        reorder(__order, |__i| __tmp_8.iter_at(__i));
    };
    assert!(
        (({ (*vec_.borrow())[0_usize].v } == 1) && ({ (*vec_.borrow())[1_usize].v } == 8))
            && ({ (*vec_.borrow())[3_usize].v } == 2)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let bags: Value<Box<[Bag]>> = Rc::new(RefCell::new(Box::new(std::array::from_fn::<_, 3, _>(
        |_| {
            let __v: Value<Bag> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Bag::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    ))));
    {
        let mut __tmp_9 = {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(__v.as_pointer(), 1);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*bags.borrow_mut())[(0) as usize].items.push(__tmp_9);
    };
    {
        let mut __tmp_10 = {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(__v.as_pointer(), 2);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*bags.borrow_mut())[(0) as usize].items.push(__tmp_10);
    };
    {
        let mut __tmp_11 = {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(__v.as_pointer(), 3);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*bags.borrow_mut())[(2) as usize].items.push(__tmp_11);
    };
    {
        let mut __tmp_12 = { bags.decay() };
        let __n = bags.decay().offset((3) as isize).iter_distance(&__tmp_12);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_12.iter_at(__x), &__tmp_12.iter_at(__y)));
        reorder(__order, |__i| __tmp_12.iter_at(__i));
    };
    assert!(
        ({
            (((*bags.borrow())[(0) as usize].items.is_empty())
                && ((*bags.borrow())[(1) as usize].items.len() == 1_usize))
                && ((*bags.borrow())[(2) as usize].items.len() == 2_usize)
        })
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let bag_vec: Value<Vec<Bag>> =
        Rc::new(RefCell::new(Vec::from_fn(3_usize, |_| <Bag>::default())));
    match (
        field_ref!(bag_vec.decay().offset(1_usize), items).as_pointer(),
        {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(__v.as_pointer(), 4);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        },
    ) {
        (__tmp_13, mut __tmp_14) => {
            __tmp_13.with_mut(|__v: &mut Vec<Tracked>| __v.push(__tmp_14));
        }
    };
    match (
        field_ref!(bag_vec.decay().offset(1_usize), items).as_pointer(),
        {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(__v.as_pointer(), 5);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        },
    ) {
        (__tmp_15, mut __tmp_16) => {
            __tmp_15.with_mut(|__v: &mut Vec<Tracked>| __v.push(__tmp_16));
        }
    };
    match (
        field_ref!(bag_vec.decay().offset(2_usize), items).as_pointer(),
        {
            {
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_2(__v.as_pointer(), 6);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        },
    ) {
        (__tmp_17, mut __tmp_18) => {
            __tmp_17.with_mut(|__v: &mut Vec<Tracked>| __v.push(__tmp_18));
        }
    };
    {
        let mut __tmp_19 = { bag_vec.decay().begin() };
        let __n = bag_vec.decay().end().iter_distance(&__tmp_19);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_19.iter_at(__x), &__tmp_19.iter_at(__y)));
        reorder(__order, |__i| __tmp_19.iter_at(__i));
    };
    assert!(
        ({
            (((*bag_vec.borrow())[0_usize].items.is_empty())
                && ((*bag_vec.borrow())[1_usize].items.len() == 1_usize))
                && (vec_elem!(bag_vec.decay().offset(2_usize), items, 1_usize).with(|__s| __s.v)
                    == 5)
        })
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    assert!(match (
        Rc::new(RefCell::new({
            let __it: Value<RandomAccessIterator<Bag>> =
                Rc::new(RefCell::new(bag_vec.decay().begin()));
            let __last: Value<RandomAccessIterator<Bag>> =
                Rc::new(RefCell::new(bag_vec.decay().end()));
            while <RandomAccessIterator<Bag> as WeaklyEqualityComparableWith>::is_not_equal(
                LvalueRef::<Const<RandomAccessIterator<Bag>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<RandomAccessIterator<Bag>>>::bind(__last.as_pointer()),
            ) && !<Bag as Cpp17EqualityComparable<Bag>>::is_equal(
                LvalueRef::<Const<Bag>>::bind(__it.borrow().iter_deref()),
                LvalueRef::<Const<Bag>>::bind(bags.decay().offset(1).clone()),
            ) {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        }))
        .as_pointer(),
        Rc::new(RefCell::new(bag_vec.decay().begin().iter_add(1_isize))).as_pointer(),
    ) {
        (__tmp_20, __tmp_21) => {
            Cpp17EqualityComparable::is_equal(
                LvalueRef::<Const<RandomAccessIterator<Bag>>>::bind((__tmp_20).clone()),
                LvalueRef::<Const<RandomAccessIterator<Bag>>>::bind((__tmp_21).clone()),
            )
        }
    });
    assert!(match (
        Rc::new(RefCell::new({
            let __it: Value<RandomAccessIterator<Bag>> =
                Rc::new(RefCell::new(bag_vec.decay().begin()));
            let __last: Value<RandomAccessIterator<Bag>> =
                Rc::new(RefCell::new(bag_vec.decay().end()));
            let mut __best = __it.borrow().clone();
            if <RandomAccessIterator<Bag> as WeaklyEqualityComparableWith>::is_not_equal(
                LvalueRef::<Const<RandomAccessIterator<Bag>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<RandomAccessIterator<Bag>>>::bind(__last.as_pointer()),
            ) {
                __it.borrow_mut().iter_inc();
                while <RandomAccessIterator<Bag> as WeaklyEqualityComparableWith>::is_not_equal(
                    LvalueRef::<Const<RandomAccessIterator<Bag>>>::bind(__it.as_pointer()),
                    LvalueRef::<Const<RandomAccessIterator<Bag>>>::bind(__last.as_pointer()),
                ) {
                    if <Bag as LessThanComparable>::is_less(
                        LvalueRef::<Const<Bag>>::bind(__best.iter_deref()),
                        LvalueRef::<Const<Bag>>::bind(__it.borrow().iter_deref()),
                    ) {
                        __best = __it.borrow().clone();
                    }
                    __it.borrow_mut().iter_inc();
                }
            }
            __best
        }))
        .as_pointer(),
        Rc::new(RefCell::new(bag_vec.decay().begin().iter_add(2_isize))).as_pointer(),
    ) {
        (__tmp_22, __tmp_23) => {
            Cpp17EqualityComparable::is_equal(
                LvalueRef::<Const<RandomAccessIterator<Bag>>>::bind((__tmp_22).clone()),
                LvalueRef::<Const<RandomAccessIterator<Bag>>>::bind((__tmp_23).clone()),
            )
        }
    });
    assert!(
        ((if <Bag as LessThanComparable>::is_less(
            LvalueRef::<Const<Bag>>::bind(bags.decay().offset(2).clone()),
            LvalueRef::<Const<Bag>>::bind(bags.decay().offset(0).clone()),
        ) {
            bags.decay().offset(2)
        } else {
            bags.decay().offset(0)
        }) == (bags.decay().offset(0)))
    );
    assert!(
        ((if <Bag as LessThanComparable>::is_less(
            LvalueRef::<Const<Bag>>::bind(bags.decay().offset(0).clone()),
            LvalueRef::<Const<Bag>>::bind(bags.decay().offset(2).clone()),
        ) {
            bags.decay().offset(2)
        } else {
            bags.decay().offset(0)
        }) == (bags.decay().offset(2)))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let bag_map: Value<Map<Bag, (Value<Bag>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    match (bag_vec.decay().offset(2_usize),) {
        (__tmp_24,) => {
            ({ (*bag_map.borrow_mut()).subscript_move(__tmp_24, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(2);
    match (bag_vec.decay().offset(0_usize),) {
        (__tmp_25,) => {
            ({ (*bag_map.borrow_mut()).subscript_move(__tmp_25, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(0);
    assert!(
        ((*(*bag_map
            .as_pointer()
            .with(|__m: &Map<Bag, (Value<Bag>, Value<i32>)>| __m.find(&bags.decay().offset(2)))
            .iter_deref()
            .upgrade()
            .deref())
        .1
        .borrow())
            == 2)
    );
    assert!(match (
        Rc::new(RefCell::new(bag_map.as_pointer().with(
            |__m: &Map<Bag, (Value<Bag>, Value<i32>)>| __m.find(&bags.decay().offset(1))
        )))
        .as_pointer(),
        Rc::new(RefCell::new(
            bag_map
                .as_pointer()
                .with(|__m: &Map<Bag, (Value<Bag>, Value<i32>)>| __m.end())
        ))
        .as_pointer(),
    ) {
        (__tmp_26, __tmp_27) => {
            Cpp17EqualityComparable::is_equal(
                LvalueRef::<Const<BidirectionalIterator<(Value<Bag>, Value<i32>)>>>::bind(
                    (__tmp_26).clone(),
                ),
                LvalueRef::<Const<BidirectionalIterator<(Value<Bag>, Value<i32>)>>>::bind(
                    (__tmp_27).clone(),
                ),
            )
        }
    });
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let moves: Value<Vec<MoveOnly>> = Rc::new(RefCell::new(Vec::new()));
    {
        let mut __tmp_28 = {
            {
                let __v: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                MoveOnly::constructor_1(__v.as_pointer(), 3);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*moves.borrow_mut()).push(__tmp_28);
    };
    {
        let mut __tmp_29 = {
            {
                let __v: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                MoveOnly::constructor_1(__v.as_pointer(), 1);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*moves.borrow_mut()).push(__tmp_29);
    };
    {
        let mut __tmp_30 = {
            {
                let __v: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                MoveOnly::constructor_1(__v.as_pointer(), 2);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*moves.borrow_mut()).push(__tmp_30);
    };
    {
        let mut __tmp_31 = { moves.decay().begin() };
        let __n = moves.decay().end().iter_distance(&__tmp_31);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_31.iter_at(__x), &__tmp_31.iter_at(__y)));
        reorder(__order, |__i| __tmp_31.iter_at(__i));
    };
    assert!(
        (({ (*moves.borrow())[0_usize].v } == 1) && ({ (*moves.borrow())[1_usize].v } == 2))
            && ({ (*moves.borrow())[2_usize].v } == 3)
    );
    {
        let mut __tmp_32 = { moves.decay().begin() };
        let __n = moves.decay().end().iter_distance(&__tmp_32);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_32.iter_at(__x);
            let __b = __tmp_32.iter_at(__y);
            if FnPtr::<fn(Ptr<MoveOnly>, Ptr<MoveOnly>) -> bool>::new(
                |a: Ptr<MoveOnly>, b: Ptr<MoveOnly>| -> bool {
                    {
                        return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
                    }
                },
            )
            .call(__a.clone(), __b.clone())
            {
                std::cmp::Ordering::Less
            } else if FnPtr::<fn(Ptr<MoveOnly>, Ptr<MoveOnly>) -> bool>::new(
                |a: Ptr<MoveOnly>, b: Ptr<MoveOnly>| -> bool {
                    {
                        return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
                    }
                },
            )
            .call(__b, __a)
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        reorder(__order, |__i| __tmp_32.iter_at(__i));
    };
    assert!(
        (({ (*moves.borrow())[0_usize].v } == 3) && ({ (*moves.borrow())[1_usize].v } == 2))
            && ({ (*moves.borrow())[2_usize].v } == 1)
    );
    return copies_0.with(|rc| *rc.borrow());
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
}
