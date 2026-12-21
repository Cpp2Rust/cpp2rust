#![feature(arbitrary_self_types)]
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct p4_2_elements_from_initializer_clauses_S {
    #[offset(0)]
    pub value: i32,
}
impl p4_2_elements_from_initializer_clauses_S {
    pub fn constructor_1(self: Ptr<Self>, mut v: i32) {
        field!(self, value).write(v);
    }
    pub fn constructor_2(
        self: Ptr<Self>,
        other: LvalueRef<Const<p4_2_elements_from_initializer_clauses_S>>,
    ) {
        let other = other.as_pointer();
        field!(self, value).write((other.with(|__s| __s.value) + 100));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct p4_2_elements_from_initializer_clauses_Pair {
    #[offset(0)]
    #[byte_size(4)]
    pub first: p4_2_elements_from_initializer_clauses_S,
    #[offset(4)]
    #[byte_size(4)]
    pub second: p4_2_elements_from_initializer_clauses_S,
}
impl p4_2_elements_from_initializer_clauses_Pair {
    pub fn constructor_2(
        self: Ptr<Self>,
        _a0: LvalueRef<Const<p4_2_elements_from_initializer_clauses_Pair>>,
    ) {
        let _a0 = _a0.as_pointer();
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            field_ptr!(self, first),
            LvalueRef::bind(field_ptr!(_a0, first)),
        );
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            field_ptr!(self, second),
            LvalueRef::bind(field_ptr!(_a0, second)),
        );
    }
    pub fn constructor_3(
        self: Ptr<Self>,
        _a0: RvalueRef<p4_2_elements_from_initializer_clauses_Pair>,
    ) {
        let _a0 = _a0.as_pointer();
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            field_ptr!(self, first),
            LvalueRef::bind(field_ptr!(_a0, first)),
        );
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            field_ptr!(self, second),
            LvalueRef::bind(field_ptr!(_a0, second)),
        );
    }
    pub fn constructor_1(self: Ptr<Self>) {
        p4_2_elements_from_initializer_clauses_S::constructor_1(field_ptr!(self, first), 0);
        p4_2_elements_from_initializer_clauses_S::constructor_1(field_ptr!(self, second), 0);
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct p4_2_elements_from_initializer_clauses_Mixed {
    #[offset(0)]
    pub number: i32,
    #[offset(4)]
    #[byte_size(4)]
    pub object: p4_2_elements_from_initializer_clauses_S,
}
impl p4_2_elements_from_initializer_clauses_Mixed {
    pub fn constructor_2(
        self: Ptr<Self>,
        _a0: LvalueRef<Const<p4_2_elements_from_initializer_clauses_Mixed>>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(self, number).write(_a0.with(|__s| __s.number));
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            field_ptr!(self, object),
            LvalueRef::bind(field_ptr!(_a0, object)),
        );
    }
    pub fn constructor_3(
        self: Ptr<Self>,
        _a0: RvalueRef<p4_2_elements_from_initializer_clauses_Mixed>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(self, number).write({ (*_a0.upgrade().deref()).number });
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            field_ptr!(self, object),
            LvalueRef::bind(field_ptr!(_a0, object)),
        );
    }
    pub fn constructor_1(self: Ptr<Self>) {
        field!(self, number).write(0_i32);
        p4_2_elements_from_initializer_clauses_S::constructor_1(field_ptr!(self, object), 0);
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(12)]
pub struct p4_2_elements_from_initializer_clauses_Outer {
    #[offset(0)]
    #[byte_size(8)]
    pub pair: p4_2_elements_from_initializer_clauses_Pair,
    #[offset(8)]
    #[byte_size(4)]
    pub last: p4_2_elements_from_initializer_clauses_S,
}
impl p4_2_elements_from_initializer_clauses_Outer {
    pub fn constructor_2(
        self: Ptr<Self>,
        _a0: LvalueRef<Const<p4_2_elements_from_initializer_clauses_Outer>>,
    ) {
        let _a0 = _a0.as_pointer();
        p4_2_elements_from_initializer_clauses_Pair::constructor_2(
            field_ptr!(self, pair),
            LvalueRef::bind(field_ptr!(_a0, pair)),
        );
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            field_ptr!(self, last),
            LvalueRef::bind(field_ptr!(_a0, last)),
        );
    }
    pub fn constructor_3(
        self: Ptr<Self>,
        _a0: RvalueRef<p4_2_elements_from_initializer_clauses_Outer>,
    ) {
        let _a0 = _a0.as_pointer();
        p4_2_elements_from_initializer_clauses_Pair::constructor_3(
            field_ptr!(self, pair),
            RvalueRef::bind(field_ptr!(_a0, pair)),
        );
        p4_2_elements_from_initializer_clauses_S::constructor_2(
            field_ptr!(self, last),
            LvalueRef::bind(field_ptr!(_a0, last)),
        );
    }
    pub fn constructor_1(self: Ptr<Self>) {
        p4_2_elements_from_initializer_clauses_Pair::constructor_1(field_ptr!(self, pair));
        p4_2_elements_from_initializer_clauses_S::constructor_1(field_ptr!(self, last), 0);
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct p4_2_elements_from_initializer_clauses_Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub pair: p4_2_elements_from_initializer_clauses_Pair,
}
impl p4_2_elements_from_initializer_clauses_Holder {
    pub fn constructor_1(self: Ptr<Self>, mut v: i32) {
        {
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(field_ptr!(self, pair), first),
                v,
            );
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(field_ptr!(self, pair), second),
                (v + 1),
            );
        };
    }
    pub fn constructor_3(
        self: Ptr<Self>,
        _a0: LvalueRef<Const<p4_2_elements_from_initializer_clauses_Holder>>,
    ) {
        let _a0 = _a0.as_pointer();
        p4_2_elements_from_initializer_clauses_Pair::constructor_2(
            field_ptr!(self, pair),
            LvalueRef::bind(field_ptr!(_a0, pair)),
        );
    }
    pub fn constructor_4(
        self: Ptr<Self>,
        _a0: RvalueRef<p4_2_elements_from_initializer_clauses_Holder>,
    ) {
        let _a0 = _a0.as_pointer();
        p4_2_elements_from_initializer_clauses_Pair::constructor_3(
            field_ptr!(self, pair),
            RvalueRef::bind(field_ptr!(_a0, pair)),
        );
    }
}
pub fn make_explicit_1(__return: Ptr<p4_2_elements_from_initializer_clauses_Pair>, mut v: i32) {
    {
        p4_2_elements_from_initializer_clauses_S::constructor_1(
            field_ptr!(__return.clone(), first),
            v,
        );
        p4_2_elements_from_initializer_clauses_S::constructor_1(
            field_ptr!(__return.clone(), second),
            (v + 1),
        );
    };
    return;
}
pub fn make_braced_2(__return: Ptr<p4_2_elements_from_initializer_clauses_Pair>, mut v: i32) {
    {
        p4_2_elements_from_initializer_clauses_S::constructor_1(
            field_ptr!(__return.clone(), first),
            v,
        );
        p4_2_elements_from_initializer_clauses_S::constructor_1(
            field_ptr!(__return.clone(), second),
            (v + 1),
        );
    };
    return;
}
pub fn sum_3(pair: LvalueRef<Const<p4_2_elements_from_initializer_clauses_Pair>>) -> i32 {
    let pair = pair.as_pointer();
    return ({ pair.with(|__s| __s.first.value) } + { pair.with(|__s| __s.second.value) });
}
pub fn test_4() {
    object!(
        local,
        (p4_2_elements_from_initializer_clauses_Pair),
        |local| {
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(local.clone(), first),
                1,
            );
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(local.clone(), second),
                2,
            );
        }
    );
    assert!(({ (*local.borrow()).first.value } == 1));
    assert!(({ (*local.borrow()).second.value } == 2));
    object!(
        copy_list,
        (p4_2_elements_from_initializer_clauses_Pair),
        |copy_list| {
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(copy_list.clone(), first),
                3,
            );
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(copy_list.clone(), second),
                4,
            );
        }
    );
    assert!(({ (*copy_list.borrow()).first.value } == 3));
    assert!(({ (*copy_list.borrow()).second.value } == 4));
    object!(
        from_explicit,
        (p4_2_elements_from_initializer_clauses_Pair),
        |from_explicit| ({ make_explicit_1(from_explicit.clone(), 5,) })
    );
    assert!(({ (*from_explicit.borrow()).first.value } == 5));
    assert!(({ (*from_explicit.borrow()).second.value } == 6));
    object!(
        from_braced,
        (p4_2_elements_from_initializer_clauses_Pair),
        |from_braced| ({ make_braced_2(from_braced.clone(), 7,) })
    );
    assert!(({ (*from_braced.borrow()).first.value } == 7));
    assert!(({ (*from_braced.borrow()).second.value } == 8));
    {
        temporary!(__tmp_0: Value<p4_2_elements_from_initializer_clauses_Pair > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(__tmp_0, {
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    field_ptr!(__tmp_0.as_pointer(), first),
                    9,
                );
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    field_ptr!(__tmp_0.as_pointer(), second),
                    10,
                );
            })
            .with(|__s| __s.second.value)
                == 10)
        )
    };
    {
        temporary!(__tmp_1: Value<p4_2_elements_from_initializer_clauses_Pair > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_1, {
                    p4_2_elements_from_initializer_clauses_S::constructor_1(
                        field_ptr!(__tmp_1.as_pointer(), first),
                        11,
                    );
                    p4_2_elements_from_initializer_clauses_S::constructor_1(
                        field_ptr!(__tmp_1.as_pointer(), second),
                        12,
                    );
                });
                sum_3(LvalueRef::bind(__tmp_1.as_pointer()))
            }) == 23)
        )
    };
    object!(
        mixed,
        (p4_2_elements_from_initializer_clauses_Mixed),
        |mixed| {
            (field_ptr!(mixed.clone(), number)).write(13);
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(mixed.clone(), object),
                14,
            );
        }
    );
    assert!(({ (*mixed.borrow()).number } == 13));
    assert!(({ (*mixed.borrow()).object.value } == 14));
    object!(
        outer,
        (p4_2_elements_from_initializer_clauses_Outer),
        |outer| {
            {
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    field_ptr!(field_ptr!(outer.clone(), pair), first),
                    15,
                );
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    field_ptr!(field_ptr!(outer.clone(), pair), second),
                    16,
                );
            };
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(outer.clone(), last),
                17,
            );
        }
    );
    assert!(({ (*outer.borrow()).pair.first.value } == 15));
    assert!(({ (*outer.borrow()).pair.second.value } == 16));
    assert!(({ (*outer.borrow()).last.value } == 17));
    object!(
        elided,
        (p4_2_elements_from_initializer_clauses_Outer),
        |elided| {
            {
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    field_ptr!(field_ptr!(elided.clone(), pair), first),
                    18,
                );
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    field_ptr!(field_ptr!(elided.clone(), pair), second),
                    19,
                );
            };
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(elided.clone(), last),
                20,
            );
        }
    );
    assert!(({ (*elided.borrow()).pair.first.value } == 18));
    assert!(({ (*elided.borrow()).last.value } == 20));
    object!(
        holder,
        p4_2_elements_from_initializer_clauses_Holder::constructor_1(21)
    );
    assert!(({ (*holder.borrow()).pair.first.value } == 21));
    assert!(({ (*holder.borrow()).pair.second.value } == 22));
    let mut yes: bool = true;
    object!(
        chosen,
        (p4_2_elements_from_initializer_clauses_Pair),
        |chosen| if yes {
            {
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    field_ptr!(chosen.clone(), first),
                    23,
                );
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    field_ptr!(chosen.clone(), second),
                    24,
                );
            };
        } else {
            {
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    field_ptr!(chosen.clone(), first),
                    25,
                );
                p4_2_elements_from_initializer_clauses_S::constructor_1(
                    field_ptr!(chosen.clone(), second),
                    26,
                );
            };
        }
    );
    assert!(({ (*chosen.borrow()).first.value } == 23));
    let mut allocated: Ptr<p4_2_elements_from_initializer_clauses_Pair> = {
        let __p = Ptr::alloc(<p4_2_elements_from_initializer_clauses_Pair>::zero_init());
        {
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(__p.clone(), first),
                27,
            );
            p4_2_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(__p.clone(), second),
                28,
            );
        };
        __p
    };
    assert!((allocated.with(|__s| __s.second.value) == 28));
    allocated.delete();
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
}
thread_local!(
    pub static copies_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct p4_2_array_elements_from_initializer_clauses_S {
    #[offset(0)]
    pub value: i32,
}
impl p4_2_array_elements_from_initializer_clauses_S {
    pub fn constructor_1(self: Ptr<Self>, mut v: i32) {
        field!(self, value).write(v);
    }
    pub fn constructor_2(
        self: Ptr<Self>,
        other: LvalueRef<Const<p4_2_array_elements_from_initializer_clauses_S>>,
    ) {
        let other = other.as_pointer();
        field!(self, value).write((other.with(|__s| __s.value) + 100));
        (*copies_5.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct p4_2_array_elements_from_initializer_clauses_Pair {
    #[offset(0)]
    #[byte_size(4)]
    pub first: p4_2_array_elements_from_initializer_clauses_S,
    #[offset(4)]
    #[byte_size(4)]
    pub second: p4_2_array_elements_from_initializer_clauses_S,
}
impl p4_2_array_elements_from_initializer_clauses_Pair {
    pub fn constructor_2(
        self: Ptr<Self>,
        _a0: LvalueRef<Const<p4_2_array_elements_from_initializer_clauses_Pair>>,
    ) {
        let _a0 = _a0.as_pointer();
        p4_2_array_elements_from_initializer_clauses_S::constructor_2(
            field_ptr!(self, first),
            LvalueRef::bind(field_ptr!(_a0, first)),
        );
        p4_2_array_elements_from_initializer_clauses_S::constructor_2(
            field_ptr!(self, second),
            LvalueRef::bind(field_ptr!(_a0, second)),
        );
    }
    pub fn constructor_3(
        self: Ptr<Self>,
        _a0: RvalueRef<p4_2_array_elements_from_initializer_clauses_Pair>,
    ) {
        let _a0 = _a0.as_pointer();
        p4_2_array_elements_from_initializer_clauses_S::constructor_2(
            field_ptr!(self, first),
            LvalueRef::bind(field_ptr!(_a0, first)),
        );
        p4_2_array_elements_from_initializer_clauses_S::constructor_2(
            field_ptr!(self, second),
            LvalueRef::bind(field_ptr!(_a0, second)),
        );
    }
    pub fn constructor_1(self: Ptr<Self>) {
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(field_ptr!(self, first), 0);
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(field_ptr!(self, second), 0);
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct p4_2_array_elements_from_initializer_clauses_WithArray {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub items: Box<[p4_2_array_elements_from_initializer_clauses_S]>,
}
impl p4_2_array_elements_from_initializer_clauses_WithArray {
    pub fn constructor_2(
        self: Ptr<Self>,
        _a0: LvalueRef<Const<p4_2_array_elements_from_initializer_clauses_WithArray>>,
    ) {
        let _a0 = _a0.as_pointer();
        for __tmp_2 in 0..2 {
            p4_2_array_elements_from_initializer_clauses_S::constructor_2(
                field_ptr!(self, items).decay().offset(__tmp_2),
                LvalueRef::bind(array_field_ptr!(_a0, items).offset(__tmp_2)),
            );
        }
    }
    pub fn constructor_3(
        self: Ptr<Self>,
        _a0: RvalueRef<p4_2_array_elements_from_initializer_clauses_WithArray>,
    ) {
        let _a0 = _a0.as_pointer();
        for __tmp_3 in 0..2 {
            p4_2_array_elements_from_initializer_clauses_S::constructor_2(
                field_ptr!(self, items).decay().offset(__tmp_3),
                LvalueRef::bind(array_field_ptr!(_a0, items).offset(__tmp_3)),
            );
        }
    }
    pub fn constructor_1(self: Ptr<Self>) {
        for __tmp_4 in 0..2 {
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(self, items).decay().offset(__tmp_4),
                0,
            );
        }
    }
}
pub fn second_of_6(items: Ptr<p4_2_array_elements_from_initializer_clauses_S>) -> i32 {
    return elem!(items, 1).with(|__s| __s.value);
}
pub fn test_7() {
    let items: Value<Box<[p4_2_array_elements_from_initializer_clauses_S]>> = Rc::new(
        RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect()),
    );
    {
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(
            items.as_pointer().decay().offset(0),
            1,
        );
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(
            items.as_pointer().decay().offset(1),
            2,
        );
    };
    assert!(({ (*items.borrow())[(0) as usize].value } == 1));
    assert!(({ (*items.borrow())[(1) as usize].value } == 2));
    let converted: Value<Box<[p4_2_array_elements_from_initializer_clauses_S]>> = Rc::new(
        RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect()),
    );
    {
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(
            converted.as_pointer().decay().offset(0),
            3,
        );
        p4_2_array_elements_from_initializer_clauses_S::constructor_1(
            converted.as_pointer().decay().offset(1),
            4,
        );
    };
    assert!(({ (*converted.borrow())[(0) as usize].value } == 3));
    assert!(({ (*converted.borrow())[(1) as usize].value } == 4));
    let pairs: Value<Box<[p4_2_array_elements_from_initializer_clauses_Pair]>> = Rc::new(
        RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect()),
    );
    {
        {
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(pairs.as_pointer().decay().offset(0), first),
                5,
            );
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(pairs.as_pointer().decay().offset(0), second),
                6,
            );
        };
        {
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(pairs.as_pointer().decay().offset(1), first),
                7,
            );
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                field_ptr!(pairs.as_pointer().decay().offset(1), second),
                8,
            );
        };
    };
    assert!(({ (*pairs.borrow())[(0) as usize].second.value } == 6));
    assert!(({ (*pairs.borrow())[(1) as usize].first.value } == 7));
    let grid: Value<Box<[Box<[p4_2_array_elements_from_initializer_clauses_S]>]>> =
        Rc::new(RefCell::new(
            (0..2)
                .map(|_| (0..2).map(|_| ZeroInitialization::zero_init()).collect())
                .collect(),
        ));
    {
        {
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                grid.as_pointer().decay().offset(0).decay().offset(0),
                9,
            );
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                grid.as_pointer().decay().offset(0).decay().offset(1),
                10,
            );
        };
        {
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                grid.as_pointer().decay().offset(1).decay().offset(0),
                11,
            );
            p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                grid.as_pointer().decay().offset(1).decay().offset(1),
                12,
            );
        };
    };
    assert!(({ (*grid.borrow())[(0) as usize][(1) as usize].value } == 10));
    assert!(({ (*grid.borrow())[(1) as usize][(0) as usize].value } == 11));
    object!(
        holder,
        (p4_2_array_elements_from_initializer_clauses_WithArray),
        |holder| {
            {
                p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                    field_ptr!(holder.clone(), items).decay().offset(0),
                    13,
                );
                p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                    field_ptr!(holder.clone(), items).decay().offset(1),
                    14,
                );
            };
        }
    );
    assert!((array_elem!(holder.as_pointer(), items, 0).with(|__s| __s.value) == 13));
    assert!((array_elem!(holder.as_pointer(), items, 1).with(|__s| __s.value) == 14));
    {
        temporary!(__tmp_5: Value<Box<[ p4_2_array_elements_from_initializer_clauses_S ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        assert!(
            (({
                temporary!(__tmp_5, {
                    p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                        __tmp_5.as_pointer().decay().offset(0),
                        15,
                    );
                    p4_2_array_elements_from_initializer_clauses_S::constructor_1(
                        __tmp_5.as_pointer().decay().offset(1),
                        16,
                    );
                });
                second_of_6(__tmp_5.decay())
            }) == 16)
        )
    };
    assert!((copies_5.with(|rc| *rc.borrow()) == 0));
}
thread_local!(
    pub static copies_8: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct p5_2_remaining_elements_from_empty_list_S {
    #[offset(0)]
    pub value: i32,
}
impl p5_2_remaining_elements_from_empty_list_S {
    pub fn constructor_1(self: Ptr<Self>, mut v: i32) {
        field!(self, value).write(v);
    }
    pub fn constructor_2(
        self: Ptr<Self>,
        other: LvalueRef<Const<p5_2_remaining_elements_from_empty_list_S>>,
    ) {
        let other = other.as_pointer();
        field!(self, value).write((other.with(|__s| __s.value) + 100));
        (*copies_8.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct p5_2_remaining_elements_from_empty_list_Pair {
    #[offset(0)]
    #[byte_size(4)]
    pub first: p5_2_remaining_elements_from_empty_list_S,
    #[offset(4)]
    #[byte_size(4)]
    pub second: p5_2_remaining_elements_from_empty_list_S,
}
impl p5_2_remaining_elements_from_empty_list_Pair {
    pub fn constructor_2(
        self: Ptr<Self>,
        _a0: LvalueRef<Const<p5_2_remaining_elements_from_empty_list_Pair>>,
    ) {
        let _a0 = _a0.as_pointer();
        p5_2_remaining_elements_from_empty_list_S::constructor_2(
            field_ptr!(self, first),
            LvalueRef::bind(field_ptr!(_a0, first)),
        );
        p5_2_remaining_elements_from_empty_list_S::constructor_2(
            field_ptr!(self, second),
            LvalueRef::bind(field_ptr!(_a0, second)),
        );
    }
    pub fn constructor_3(
        self: Ptr<Self>,
        _a0: RvalueRef<p5_2_remaining_elements_from_empty_list_Pair>,
    ) {
        let _a0 = _a0.as_pointer();
        p5_2_remaining_elements_from_empty_list_S::constructor_2(
            field_ptr!(self, first),
            LvalueRef::bind(field_ptr!(_a0, first)),
        );
        p5_2_remaining_elements_from_empty_list_S::constructor_2(
            field_ptr!(self, second),
            LvalueRef::bind(field_ptr!(_a0, second)),
        );
    }
    pub fn constructor_1(self: Ptr<Self>) {
        p5_2_remaining_elements_from_empty_list_S::constructor_1(field_ptr!(self, first), 7);
        p5_2_remaining_elements_from_empty_list_S::constructor_1(field_ptr!(self, second), 7);
    }
}
pub fn test_9() {
    let filled: Value<Box<[p5_2_remaining_elements_from_empty_list_S]>> = Rc::new(RefCell::new(
        (0..4).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        p5_2_remaining_elements_from_empty_list_S::constructor_1(
            filled.as_pointer().decay().offset(0),
            1,
        );
        for __tmp_6 in 1..4 {
            p5_2_remaining_elements_from_empty_list_S::constructor_1(
                filled.as_pointer().decay().offset(__tmp_6),
                7,
            );
        }
    };
    assert!(({ (*filled.borrow())[(0) as usize].value } == 1));
    assert!(({ (*filled.borrow())[(1) as usize].value } == 7));
    assert!(({ (*filled.borrow())[(3) as usize].value } == 7));
    let empty: Value<Box<[p5_2_remaining_elements_from_empty_list_S]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        for __tmp_7 in 0..3 {
            p5_2_remaining_elements_from_empty_list_S::constructor_1(
                empty.as_pointer().decay().offset(__tmp_7),
                7,
            );
        }
    };
    assert!(({ (*empty.borrow())[(0) as usize].value } == 7));
    assert!(({ (*empty.borrow())[(2) as usize].value } == 7));
    object!(
        partial,
        (p5_2_remaining_elements_from_empty_list_Pair),
        |partial| {
            p5_2_remaining_elements_from_empty_list_S::constructor_1(
                field_ptr!(partial.clone(), first),
                2,
            );
            p5_2_remaining_elements_from_empty_list_S::constructor_1(
                field_ptr!(partial.clone(), second),
                7,
            );
        }
    );
    assert!(({ (*partial.borrow()).first.value } == 2));
    assert!(({ (*partial.borrow()).second.value } == 7));
    let pairs: Value<Box<[p5_2_remaining_elements_from_empty_list_Pair]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        {
            p5_2_remaining_elements_from_empty_list_S::constructor_1(
                field_ptr!(pairs.as_pointer().decay().offset(0), first),
                3,
            );
            p5_2_remaining_elements_from_empty_list_S::constructor_1(
                field_ptr!(pairs.as_pointer().decay().offset(0), second),
                4,
            );
        };
        for __tmp_8 in 1..3 {
            {
                p5_2_remaining_elements_from_empty_list_S::constructor_1(
                    field_ptr!(pairs.as_pointer().decay().offset(__tmp_8), first),
                    7,
                );
                p5_2_remaining_elements_from_empty_list_S::constructor_1(
                    field_ptr!(pairs.as_pointer().decay().offset(__tmp_8), second),
                    7,
                );
            };
        }
    };
    assert!(({ (*pairs.borrow())[(0) as usize].second.value } == 4));
    assert!(({ (*pairs.borrow())[(2) as usize].first.value } == 7));
    assert!((copies_8.with(|rc| *rc.borrow()) == 0));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_4() });
    ({ test_7() });
    ({ test_9() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = copies_5.with(|_| ());
    let _ = copies_8.with(|_| ());
}
