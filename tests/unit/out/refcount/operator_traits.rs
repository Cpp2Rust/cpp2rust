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
#[byte_size(4)]
pub struct Lt {
    #[offset(0)]
    pub v: i32,
}
impl Lt {
    pub fn operator_lt(this: Ptr<Self>, o: Ptr<Lt>) -> bool {
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
}
comparisons!(
    Lt,
    is_less = |__lhs, __rhs| { ({ Lt::operator_lt((__lhs).clone(), (__rhs).clone(),) }) },
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Eq {
    #[offset(0)]
    pub v: i32,
}
impl Eq {
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<Eq>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
comparisons!(
    Eq,
    is_equal = |__lhs, __rhs| { ({ Eq::operator_eq((__lhs).clone(), (__rhs).clone(),) }) },
    is_not_equal = |__lhs, __rhs| { !({ Eq::operator_eq((__lhs).clone(), (__rhs).clone(),) }) },
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Cmp {
    #[offset(0)]
    pub v: i32,
}
impl Cmp {
    pub fn operator_cmp(this: Ptr<Self>, o: Ptr<Cmp>) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.v)),
            &(o.with(|__s| __s.v)),
        ));
    }
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<Cmp>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
comparisons!(
    Cmp,
    is_equal = |__lhs, __rhs| { ({ Cmp::operator_eq((__lhs).clone(), (__rhs).clone(),) }) },
    is_not_equal = |__lhs, __rhs| { !({ Cmp::operator_eq((__lhs).clone(), (__rhs).clone(),) }) },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) })
    },
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Free {
    #[offset(0)]
    pub v: i32,
}
comparisons!(
    Free,
    is_equal = |__lhs, __rhs| { ({ operator_eq_0((__lhs).clone(), (__rhs).clone(),) }) },
    is_not_equal = |__lhs, __rhs| { !({ operator_eq_0((__lhs).clone(), (__rhs).clone(),) }) },
    is_less = |__lhs, __rhs| { ({ operator_lt_1((__lhs).clone(), (__rhs).clone(),) }) },
);
pub fn operator_lt_1(a: Ptr<Free>, b: Ptr<Free>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn operator_eq_0(a: Ptr<Free>, b: Ptr<Free>) -> bool {
    return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
}
pub fn operator_eq_2(a: Ptr<Wrapped_int_>, b: Ptr<Wrapped_int_>) -> bool {
    return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
}
pub fn operator_lt_3(a: Ptr<Wrapped_int_>, b: Ptr<Wrapped_int_>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Wrapped_int_ {
    #[offset(0)]
    pub v: i32,
}
comparisons!(
    Wrapped_int_,
    is_equal = |__lhs, __rhs| { ({ operator_eq_2((__lhs).clone(), (__rhs).clone(),) }) },
    is_not_equal = |__lhs, __rhs| { !({ operator_eq_2((__lhs).clone(), (__rhs).clone(),) }) },
    is_less = |__lhs, __rhs| { ({ operator_lt_3((__lhs).clone(), (__rhs).clone(),) }) },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut w: Wrapped_int_ = Wrapped_int_ { v: 2 };
    assert!((w.v == 2));
    let lts: Value<CxxVector<Lt, CxxStdAllocator<Lt>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Lt , CxxStdAllocator<Lt > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ Lt { v : 3 , } , Lt { v : 1 , } , Lt { v : 2 , } , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<Lt >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    {
        let mut __tmp_0 = {
            CxxVector::begin(
                (lts.as_pointer()).bind::<LvalueRef<CxxVector<Lt, CxxStdAllocator<Lt>>>>(),
            )
        };
        let __n = CxxVector::end(
            (lts.as_pointer()).bind::<LvalueRef<CxxVector<Lt, CxxStdAllocator<Lt>>>>(),
        )
        .iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_0.iter_at(__x), &__tmp_0.iter_at(__y)));
        reorder(__order, |__i| __tmp_0.iter_at(__i));
    };
    assert!(
        ((CxxVector::element(
            (lts.as_pointer()).bind::<LvalueRef<CxxVector<Lt, CxxStdAllocator<Lt>>>>(),
            0_usize
        )
        .with(|__s| __s.v)
            == 1)
            && (CxxVector::element(
                (lts.as_pointer()).bind::<LvalueRef<CxxVector<Lt, CxxStdAllocator<Lt>>>>(),
                1_usize
            )
            .with(|__s| __s.v)
                == 2))
            && (CxxVector::element(
                (lts.as_pointer()).bind::<LvalueRef<CxxVector<Lt, CxxStdAllocator<Lt>>>>(),
                2_usize
            )
            .with(|__s| __s.v)
                == 3)
    );
    let eqs: Value<CxxVector<Eq, CxxStdAllocator<Eq>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Eq , CxxStdAllocator<Eq > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ Eq { v : 1 , } , Eq { v : 2 , } , Eq { v : 3 , } , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<Eq >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let two: Value<Eq> = Rc::new(RefCell::new(Eq { v: 2 }));
    let nine: Value<Eq> = Rc::new(RefCell::new(Eq { v: 9 }));
    assert!(
        ({
            let __it: Value<RandomAccessIterator<Eq>> = Rc::new(RefCell::new(CxxVector::begin(
                (eqs.as_pointer()).bind::<LvalueRef<CxxVector<Eq, CxxStdAllocator<Eq>>>>(),
            )));
            let __last: Value<RandomAccessIterator<Eq>> = Rc::new(RefCell::new(CxxVector::end(
                (eqs.as_pointer()).bind::<LvalueRef<CxxVector<Eq, CxxStdAllocator<Eq>>>>(),
            )));
            while <RandomAccessIterator<Eq> as NotEqualComparable>::is_not_equal(
                __it.as_pointer().bind(),
                __last.as_pointer().bind(),
            ) && !<Eq as Cpp17EqualityComparable<Eq>>::is_equal(
                __it.borrow().iter_deref().bind(),
                two.as_pointer().clone().bind(),
            ) {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        }
        .iter_deref()
        .with(|__s| __s.v)
            == 2)
    );
    assert!(match (
        Rc::new(RefCell::new({
            let __it: Value<RandomAccessIterator<Eq>> = Rc::new(RefCell::new(CxxVector::begin(
                (eqs.as_pointer()).bind::<LvalueRef<CxxVector<Eq, CxxStdAllocator<Eq>>>>(),
            )));
            let __last: Value<RandomAccessIterator<Eq>> = Rc::new(RefCell::new(CxxVector::end(
                (eqs.as_pointer()).bind::<LvalueRef<CxxVector<Eq, CxxStdAllocator<Eq>>>>(),
            )));
            while <RandomAccessIterator<Eq> as NotEqualComparable>::is_not_equal(
                __it.as_pointer().bind(),
                __last.as_pointer().bind(),
            ) && !<Eq as Cpp17EqualityComparable<Eq>>::is_equal(
                __it.borrow().iter_deref().bind(),
                nine.as_pointer().clone().bind(),
            ) {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        }))
        .as_pointer(),
        Rc::new(RefCell::new(CxxVector::end(
            (eqs.as_pointer()).bind::<LvalueRef<CxxVector<Eq, CxxStdAllocator<Eq>>>>()
        )))
        .as_pointer(),
    ) {
        (__tmp_1, __tmp_2) => {
            Cpp17EqualityComparable::is_equal(
                ((__tmp_1).clone()).bind::<LvalueRef<Const<RandomAccessIterator<Eq>>>>(),
                ((__tmp_2).clone()).bind::<LvalueRef<Const<RandomAccessIterator<Eq>>>>(),
            )
        }
    });
    let cmps: Value<CxxVector<Cmp, CxxStdAllocator<Cmp>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Cmp , CxxStdAllocator<Cmp > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ Cmp { v : 3 , } , Cmp { v : 1 , } , Cmp { v : 2 , } , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<Cmp >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    {
        let mut __tmp_3 = {
            CxxVector::begin(
                (cmps.as_pointer()).bind::<LvalueRef<CxxVector<Cmp, CxxStdAllocator<Cmp>>>>(),
            )
        };
        let __n = CxxVector::end(
            (cmps.as_pointer()).bind::<LvalueRef<CxxVector<Cmp, CxxStdAllocator<Cmp>>>>(),
        )
        .iter_distance(&__tmp_3);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_3.iter_at(__x), &__tmp_3.iter_at(__y)));
        reorder(__order, |__i| __tmp_3.iter_at(__i));
    };
    assert!(
        (CxxVector::element(
            (cmps.as_pointer()).bind::<LvalueRef<CxxVector<Cmp, CxxStdAllocator<Cmp>>>>(),
            0_usize
        )
        .with(|__s| __s.v)
            == 1)
            && (CxxVector::element(
                (cmps.as_pointer()).bind::<LvalueRef<CxxVector<Cmp, CxxStdAllocator<Cmp>>>>(),
                2_usize
            )
            .with(|__s| __s.v)
                == 3)
    );
    let three: Value<Cmp> = Rc::new(RefCell::new(Cmp { v: 3 }));
    assert!(
        ({
            let __it: Value<RandomAccessIterator<Cmp>> = Rc::new(RefCell::new(CxxVector::begin(
                (cmps.as_pointer()).bind::<LvalueRef<CxxVector<Cmp, CxxStdAllocator<Cmp>>>>(),
            )));
            let __last: Value<RandomAccessIterator<Cmp>> = Rc::new(RefCell::new(CxxVector::end(
                (cmps.as_pointer()).bind::<LvalueRef<CxxVector<Cmp, CxxStdAllocator<Cmp>>>>(),
            )));
            while <RandomAccessIterator<Cmp> as NotEqualComparable>::is_not_equal(
                __it.as_pointer().bind(),
                __last.as_pointer().bind(),
            ) && !<Cmp as Cpp17EqualityComparable<Cmp>>::is_equal(
                __it.borrow().iter_deref().bind(),
                three.as_pointer().clone().bind(),
            ) {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        }
        .iter_deref()
        .with(|__s| __s.v)
            == 3)
    );
    let frees: Value<CxxVector<Free, CxxStdAllocator<Free>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Free , CxxStdAllocator<Free > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ Free { v : 2 , } , Free { v : 1 , } , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<Free >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    {
        let mut __tmp_4 = {
            CxxVector::begin(
                (frees.as_pointer()).bind::<LvalueRef<CxxVector<Free, CxxStdAllocator<Free>>>>(),
            )
        };
        let __n = CxxVector::end(
            (frees.as_pointer()).bind::<LvalueRef<CxxVector<Free, CxxStdAllocator<Free>>>>(),
        )
        .iter_distance(&__tmp_4);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_4.iter_at(__x), &__tmp_4.iter_at(__y)));
        reorder(__order, |__i| __tmp_4.iter_at(__i));
    };
    assert!(
        (CxxVector::element(
            (frees.as_pointer()).bind::<LvalueRef<CxxVector<Free, CxxStdAllocator<Free>>>>(),
            0_usize
        )
        .with(|__s| __s.v)
            == 1)
    );
    let ftwo: Value<Free> = Rc::new(RefCell::new(Free { v: 2 }));
    assert!(
        ({
            let __it: Value<RandomAccessIterator<Free>> = Rc::new(RefCell::new(CxxVector::begin(
                (frees.as_pointer()).bind::<LvalueRef<CxxVector<Free, CxxStdAllocator<Free>>>>(),
            )));
            let __last: Value<RandomAccessIterator<Free>> = Rc::new(RefCell::new(CxxVector::end(
                (frees.as_pointer()).bind::<LvalueRef<CxxVector<Free, CxxStdAllocator<Free>>>>(),
            )));
            while <RandomAccessIterator<Free> as NotEqualComparable>::is_not_equal(
                __it.as_pointer().bind(),
                __last.as_pointer().bind(),
            ) && !<Free as Cpp17EqualityComparable<Free>>::is_equal(
                __it.borrow().iter_deref().bind(),
                ftwo.as_pointer().clone().bind(),
            ) {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        }
        .iter_deref()
        .with(|__s| __s.v)
            == 2)
    );
    let m: Value<Map<Lt, (Value<Lt>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(Lt { v: 2 })).as_pointer(),) {
        (__tmp_5,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_5, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(20);
    match (Rc::new(RefCell::new(Lt { v: 1 })).as_pointer(),) {
        (__tmp_6,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_6, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(10);
    assert!(
        ((*(*m
            .as_pointer()
            .with(|__m: &Map<Lt, (Value<Lt>, Value<i32>)>| __m.begin())
            .iter_deref()
            .upgrade()
            .deref())
        .1
        .borrow())
            == 10)
    );
    assert!(
        ((match (Rc::new(RefCell::new(Lt { v: 2 })).as_pointer(),) {
            (__tmp_7,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_7, |__k| cpp_move!(__k), || 0_i32) })
            }
        }
        .read())
            == 20)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
