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
#[derive(CppRecord, Destructible, Swappable, Conversions)]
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
        this.write(<Self as Default>::default());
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
comparisons!(
    Tracked,
    is_less = |__lhs, __rhs| { ({ operator_lt_1((__lhs).clone(), (__rhs).clone(),) }) },
);
impl Default for Tracked {
    fn default() -> Self {
        { Tracked { v: 0 } }
    }
}
pub fn operator_lt_1(a: Ptr<Tracked>, b: Ptr<Tracked>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn greater_2(a: Ptr<Tracked>, b: Ptr<Tracked>) -> bool {
    return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
}
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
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
comparisons!(
    MoveOnly,
    is_less = |__lhs, __rhs| { ({ operator_lt_3((__lhs).clone(), (__rhs).clone(),) }) },
);
pub fn operator_lt_3(a: Ptr<MoveOnly>, b: Ptr<MoveOnly>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct Bag {
    #[offset(0)]
    #[byte_size(24)]
    pub items: CxxVector<Tracked, CxxStdAllocator<Tracked>>,
}
impl Bag {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
comparisons!(
    Bag,
    is_equal = |__lhs, __rhs| { ({ operator_eq_4((__lhs).clone(), (__rhs).clone(),) }) },
    is_less = |__lhs, __rhs| { ({ operator_lt_5((__lhs).clone(), (__rhs).clone(),) }) },
);
impl Default for Bag {
    fn default() -> Self {
        {
            Bag {
                items: {
                    object!(__v, CxxVector<Tracked , CxxStdAllocator<Tracked > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
pub fn operator_lt_5(a: Ptr<Bag>, b: Ptr<Bag>) -> bool {
    return ({
        CxxVector::size(
            (field_ptr!(a, items))
                .bind::<LvalueRef<Const<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>>(),
        )
    } < {
        CxxVector::size(
            (field_ptr!(b, items))
                .bind::<LvalueRef<Const<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>>(),
        )
    });
}
pub fn operator_eq_4(a: Ptr<Bag>, b: Ptr<Bag>) -> bool {
    return ({
        CxxVector::size(
            (field_ptr!(a, items))
                .bind::<LvalueRef<Const<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>>(),
        )
    } == {
        CxxVector::size(
            (field_ptr!(b, items))
                .bind::<LvalueRef<Const<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>>(),
        )
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let arr: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
        (0..5).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        Tracked::constructor_2(arr.as_pointer().decay().offset(0), 3);
        Tracked::constructor_2(arr.as_pointer().decay().offset(1), 1);
        Tracked::constructor_2(arr.as_pointer().decay().offset(2), 4);
        Tracked::constructor_2(arr.as_pointer().decay().offset(3), 1);
        Tracked::constructor_2(arr.as_pointer().decay().offset(4), 5);
    };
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
    let vec_: Value<CxxVector<Tracked, CxxStdAllocator<Tracked>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Tracked , CxxStdAllocator<Tracked > >);
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::reserve(
        (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
        4_usize,
    );
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 7);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 8);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let mut __tmp_1 = {
            CxxVector::begin(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            )
        };
        let __n = CxxVector::end(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
        )
        .iter_distance(&__tmp_1);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_1.iter_at(__x), &__tmp_1.iter_at(__y)));
        reorder(__order, |__i| __tmp_1.iter_at(__i));
    };
    assert!(
        (((CxxVector::element(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            0_usize
        )
        .with(|__s| __s.v)
            == 1)
            && (CxxVector::element(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
                1_usize
            )
            .with(|__s| __s.v)
                == 2))
            && (CxxVector::element(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
                2_usize
            )
            .with(|__s| __s.v)
                == 7))
            && (CxxVector::element(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
                3_usize
            )
            .with(|__s| __s.v)
                == 8)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        let mut __tmp_2 = {
            CxxVector::begin(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            )
        };
        let __n = CxxVector::end(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
        )
        .iter_distance(&__tmp_2);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_2.iter_at(__x);
            let __b = __tmp_2.iter_at(__y);
            if greater_2.call(__a.clone(), __b.clone()) {
                std::cmp::Ordering::Less
            } else if greater_2.call(__b, __a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        reorder(__order, |__i| __tmp_2.iter_at(__i));
    };
    assert!(
        (CxxVector::element(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            0_usize
        )
        .with(|__s| __s.v)
            == 8)
            && (CxxVector::element(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
                3_usize
            )
            .with(|__s| __s.v)
                == 1)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        let mut __tmp_3 = {
            CxxVector::begin(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            )
        };
        let __n = CxxVector::end(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
        )
        .iter_distance(&__tmp_3);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_3.iter_at(__x);
            let __b = __tmp_3.iter_at(__y);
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
        reorder(__order, |__i| __tmp_3.iter_at(__i));
    };
    assert!(
        (CxxVector::element(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            0_usize
        )
        .with(|__s| __s.v)
            == 1)
            && (CxxVector::element(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
                3_usize
            )
            .with(|__s| __s.v)
                == 8)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        let mut __tmp_4 = {
            CxxVector::begin(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            )
            .iter_add(1_isize)
        };
        let __n = CxxVector::end(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
        )
        .iter_distance(&__tmp_4);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_4.iter_at(__x);
            let __b = __tmp_4.iter_at(__y);
            if greater_2.call(__a.clone(), __b.clone()) {
                std::cmp::Ordering::Less
            } else if greater_2.call(__b, __a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        reorder(__order, |__i| __tmp_4.iter_at(__i));
    };
    assert!(
        ((CxxVector::element(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            0_usize
        )
        .with(|__s| __s.v)
            == 1)
            && (CxxVector::element(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
                1_usize
            )
            .with(|__s| __s.v)
                == 8))
            && (CxxVector::element(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
                3_usize
            )
            .with(|__s| __s.v)
                == 2)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let bags: Value<Box<[Bag]>> = Rc::new(RefCell::new(
        (0..3).map(|_| <Bag>::default()).collect::<Box<[Bag]>>(),
    ));
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(bags.decay().offset(0), items))
                .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(bags.decay().offset(0), items))
                .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(bags.decay().offset(2), items))
                .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let mut __tmp_5 = { bags.decay() };
        let __n = bags.decay().offset((3) as isize).iter_distance(&__tmp_5);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_5.iter_at(__x), &__tmp_5.iter_at(__y)));
        reorder(__order, |__i| __tmp_5.iter_at(__i));
    };
    assert!(
        ((CxxVector::empty(
            (field_ptr!(bags.decay().offset(0), items))
                .bind::<LvalueRef<Const<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>>()
        )) && (CxxVector::size(
            (field_ptr!(bags.decay().offset(1), items))
                .bind::<LvalueRef<Const<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>>()
        ) == 1_usize))
            && (CxxVector::size(
                (field_ptr!(bags.decay().offset(2), items))
                    .bind::<LvalueRef<Const<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>>()
            ) == 2_usize)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let bag_vec: Value<CxxVector<Bag, CxxStdAllocator<Bag>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Bag , CxxStdAllocator<Bag > >, |__this| Constructor::constructor(__this, (3_usize ,)));
        move_constructed(&__v.as_pointer())
    }));
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 4);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(
                CxxVector::element(
                    (bag_vec.as_pointer())
                        .bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
                    1_usize
                ),
                items
            ))
            .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 5);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(
                CxxVector::element(
                    (bag_vec.as_pointer())
                        .bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
                    1_usize
                ),
                items
            ))
            .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 6);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(
                CxxVector::element(
                    (bag_vec.as_pointer())
                        .bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
                    2_usize
                ),
                items
            ))
            .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let mut __tmp_6 = {
            CxxVector::begin(
                (bag_vec.as_pointer()).bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
            )
        };
        let __n = CxxVector::end(
            (bag_vec.as_pointer()).bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
        )
        .iter_distance(&__tmp_6);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_6.iter_at(__x), &__tmp_6.iter_at(__y)));
        reorder(__order, |__i| __tmp_6.iter_at(__i));
    };
    assert!(
        ((CxxVector::empty(
            (field_ptr!(
                CxxVector::element(
                    (bag_vec.as_pointer())
                        .bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
                    0_usize
                ),
                items
            ))
            .bind::<LvalueRef<Const<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>>()
        )) && (CxxVector::size(
            (field_ptr!(
                CxxVector::element(
                    (bag_vec.as_pointer())
                        .bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
                    1_usize
                ),
                items
            ))
            .bind::<LvalueRef<Const<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>>()
        ) == 1_usize))
            && (CxxVector::element(
                (field_ptr!(
                    CxxVector::element(
                        (bag_vec.as_pointer())
                            .bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
                        2_usize
                    ),
                    items
                ))
                .bind::<LvalueRef<CxxVector<Tracked, CxxStdAllocator<Tracked>>>>(),
                1_usize
            )
            .with(|__s| __s.v)
                == 5)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    assert!(match (
        Rc::new(RefCell::new({
            let __it: Value<RandomAccessIterator<Bag>> = Rc::new(RefCell::new(CxxVector::begin(
                (bag_vec.as_pointer()).bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
            )));
            let __last: Value<RandomAccessIterator<Bag>> = Rc::new(RefCell::new(CxxVector::end(
                (bag_vec.as_pointer()).bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
            )));
            while <RandomAccessIterator<Bag> as NotEqualComparable>::is_not_equal(
                __it.as_pointer().bind(),
                __last.as_pointer().bind(),
            ) && !<Bag as Cpp17EqualityComparable<Bag>>::is_equal(
                __it.borrow().iter_deref().bind(),
                bags.decay().offset(1).clone().bind(),
            ) {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        }))
        .as_pointer(),
        Rc::new(RefCell::new(
            CxxVector::begin(
                (bag_vec.as_pointer()).bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>()
            )
            .iter_add(1_isize)
        ))
        .as_pointer(),
    ) {
        (__tmp_7, __tmp_8) => {
            Cpp17EqualityComparable::is_equal(
                ((__tmp_7).clone()).bind::<LvalueRef<Const<RandomAccessIterator<Bag>>>>(),
                ((__tmp_8).clone()).bind::<LvalueRef<Const<RandomAccessIterator<Bag>>>>(),
            )
        }
    });
    assert!(match (
        Rc::new(RefCell::new({
            let __it: Value<RandomAccessIterator<Bag>> = Rc::new(RefCell::new(CxxVector::begin(
                (bag_vec.as_pointer()).bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
            )));
            let __last: Value<RandomAccessIterator<Bag>> = Rc::new(RefCell::new(CxxVector::end(
                (bag_vec.as_pointer()).bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
            )));
            let mut __best = __it.borrow().clone();
            if <RandomAccessIterator<Bag> as NotEqualComparable>::is_not_equal(
                __it.as_pointer().bind(),
                __last.as_pointer().bind(),
            ) {
                __it.borrow_mut().iter_inc();
                while <RandomAccessIterator<Bag> as NotEqualComparable>::is_not_equal(
                    __it.as_pointer().bind(),
                    __last.as_pointer().bind(),
                ) {
                    if <Bag as LessThanComparable>::is_less(
                        __best.iter_deref().bind(),
                        __it.borrow().iter_deref().bind(),
                    ) {
                        __best = __it.borrow().clone();
                    }
                    __it.borrow_mut().iter_inc();
                }
            }
            __best
        }))
        .as_pointer(),
        Rc::new(RefCell::new(
            CxxVector::begin(
                (bag_vec.as_pointer()).bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>()
            )
            .iter_add(2_isize)
        ))
        .as_pointer(),
    ) {
        (__tmp_9, __tmp_10) => {
            Cpp17EqualityComparable::is_equal(
                ((__tmp_9).clone()).bind::<LvalueRef<Const<RandomAccessIterator<Bag>>>>(),
                ((__tmp_10).clone()).bind::<LvalueRef<Const<RandomAccessIterator<Bag>>>>(),
            )
        }
    });
    assert!(
        ((if <Bag as LessThanComparable>::is_less(
            bags.decay().offset(2).clone().bind(),
            bags.decay().offset(0).clone().bind()
        ) {
            bags.decay().offset(2)
        } else {
            bags.decay().offset(0)
        }) == (bags.decay().offset(0)))
    );
    assert!(
        ((if <Bag as LessThanComparable>::is_less(
            bags.decay().offset(0).clone().bind(),
            bags.decay().offset(2).clone().bind()
        ) {
            bags.decay().offset(2)
        } else {
            bags.decay().offset(0)
        }) == (bags.decay().offset(2)))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let bag_map: Value<Map<Bag, (Value<Bag>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    match (CxxVector::element(
        (bag_vec.as_pointer()).bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
        2_usize,
    ),)
    {
        (__tmp_11,) => {
            ({ (*bag_map.borrow_mut()).subscript_move(__tmp_11, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(2);
    match (CxxVector::element(
        (bag_vec.as_pointer()).bind::<LvalueRef<CxxVector<Bag, CxxStdAllocator<Bag>>>>(),
        0_usize,
    ),)
    {
        (__tmp_12,) => {
            ({ (*bag_map.borrow_mut()).subscript_move(__tmp_12, |__k| cpp_move!(__k), || 0_i32) })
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
        (__tmp_13, __tmp_14) => {
            Cpp17EqualityComparable::is_equal(
                ((__tmp_13).clone())
                    .bind::<LvalueRef<Const<BidirectionalIterator<(Value<Bag>, Value<i32>)>>>>(),
                ((__tmp_14).clone())
                    .bind::<LvalueRef<Const<BidirectionalIterator<(Value<Bag>, Value<i32>)>>>>(),
            )
        }
    });
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let moves: Value<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<MoveOnly , CxxStdAllocator<MoveOnly > >);
        move_constructed(&__v.as_pointer())
    }));
    {
        let __init: Value<MoveOnly> = Rc::new(RefCell::new({
            let __v: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            MoveOnly::constructor_1(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (moves.as_pointer())
                .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
            (RvalueRef::<MoveOnly>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<MoveOnly> = Rc::new(RefCell::new({
            let __v: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            MoveOnly::constructor_1(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (moves.as_pointer())
                .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
            (RvalueRef::<MoveOnly>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<MoveOnly> = Rc::new(RefCell::new({
            let __v: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            MoveOnly::constructor_1(__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (moves.as_pointer())
                .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
            (RvalueRef::<MoveOnly>::bind(__init.as_pointer()),),
        )
    };
    {
        let mut __tmp_15 = {
            CxxVector::begin(
                (moves.as_pointer())
                    .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
            )
        };
        let __n = CxxVector::end(
            (moves.as_pointer())
                .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
        )
        .iter_distance(&__tmp_15);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_15.iter_at(__x), &__tmp_15.iter_at(__y)));
        reorder(__order, |__i| __tmp_15.iter_at(__i));
    };
    assert!(
        ((CxxVector::element(
            (moves.as_pointer())
                .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
            0_usize
        )
        .with(|__s| __s.v)
            == 1)
            && (CxxVector::element(
                (moves.as_pointer())
                    .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
                1_usize
            )
            .with(|__s| __s.v)
                == 2))
            && (CxxVector::element(
                (moves.as_pointer())
                    .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
                2_usize
            )
            .with(|__s| __s.v)
                == 3)
    );
    {
        let mut __tmp_16 = {
            CxxVector::begin(
                (moves.as_pointer())
                    .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
            )
        };
        let __n = CxxVector::end(
            (moves.as_pointer())
                .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
        )
        .iter_distance(&__tmp_16);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_16.iter_at(__x);
            let __b = __tmp_16.iter_at(__y);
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
        reorder(__order, |__i| __tmp_16.iter_at(__i));
    };
    assert!(
        ((CxxVector::element(
            (moves.as_pointer())
                .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
            0_usize
        )
        .with(|__s| __s.v)
            == 3)
            && (CxxVector::element(
                (moves.as_pointer())
                    .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
                1_usize
            )
            .with(|__s| __s.v)
                == 2))
            && (CxxVector::element(
                (moves.as_pointer())
                    .bind::<LvalueRef<CxxVector<MoveOnly, CxxStdAllocator<MoveOnly>>>>(),
                2_usize
            )
            .with(|__s| __s.v)
                == 1)
    );
    return copies_0.with(|rc| *rc.borrow());
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
}
