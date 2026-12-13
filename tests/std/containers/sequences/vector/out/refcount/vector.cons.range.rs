extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static constructions_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise, Swappable)]
#[memberwise(copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, LvalueRef<Const<Foo >>)]
#[constructor(constructor_4, RvalueRef<Foo >)]
#[byte_size(4)]
pub struct Foo {
    #[offset(0)]
    pub v: i32,
}
impl Foo {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        (*constructions_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, kv: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let kv = kv.as_pointer();
        field!(this, v).write((*(*kv.upgrade().deref()).1.borrow()));
        (*constructions_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<Foo>>) {
        let other = other.as_pointer();
        field!(this, v).write(other.with(|__s| __s.v));
        (*constructions_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<Foo>) {
        let other = other.as_pointer();
        field!(this, v).write(other.with(|__s| __s.v));
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn test_2() {
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5])));
    constructions_0.with(|rc| *rc.borrow_mut() = 0);
    moves_1.with(|rc| *rc.borrow_mut() = 0);
    object!(v, (CxxVector<Foo>), |v| {
        DefaultConstructible::default_constructor((v.clone()));
        CxxVector::insert_iterators(
            (v.clone()).bind_lvalue(),
            CxxVector::end((v.clone()).bind_lvalue()),
            src.decay(),
            src.decay().offset((5) as isize),
        );
    });
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v)
                == 1))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 4_usize).with(|__s| __s.v) == 5)
    );
    assert!((constructions_0.with(|rc| *rc.borrow()) == 5));
    assert!((moves_1.with(|rc| *rc.borrow()) == 0));
}
pub fn test_3() {
    let src: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_src =
        std::mem::DropGuard::new(src.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        let k: Value<i32> = Rc::new(RefCell::new(1));
        'loop_: while ((*k.borrow()) <= 5) {
            'for_body: {
                let __rhs = ((*k.borrow()) * 10);
                ({ (*src.borrow_mut()).subscript(k.as_pointer(), || 0_i32) }).write(__rhs);
            }
            (*k.borrow_mut()).prefix_inc();
        }
    }
    constructions_0.with(|rc| *rc.borrow_mut() = 0);
    moves_1.with(|rc| *rc.borrow_mut() = 0);
    object!(v, (CxxVector<Foo>), |v| {
        DefaultConstructible::default_constructor((v.clone()));
        CxxVector::insert_iterators(
            (v.clone()).bind_lvalue(),
            CxxVector::end((v.clone()).bind_lvalue()),
            src.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin()),
            src.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()),
        );
    });
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v)
                == 10))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 4_usize).with(|__s| __s.v)
                == 50)
    );
    assert!((constructions_0.with(|rc| *rc.borrow()) == 5));
    assert!((moves_1.with(|rc| *rc.borrow()) == 0));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p10_input_iterators_Input {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl p10_input_iterators_Input {
    pub fn operator_deref(this: Ptr<Self>) -> Ptr<i32> {
        return this.with(|__s| __s.p.clone());
    }
    pub fn operator_inc_2(this: Ptr<Self>) -> Ptr<p10_input_iterators_Input> {
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return (this).clone();
    }
    pub fn operator_post_inc_3(this: Ptr<Self>, mut _a0: i32) -> p10_input_iterators_Input {
        let mut old: p10_input_iterators_Input = (*this.upgrade().deref()).clone();
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return old;
    }
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<p10_input_iterators_Input>) -> bool {
        return ({ this.with(|__s| __s.p.clone()) } == { other.with(|__s| __s.p.clone()) });
    }
    pub fn operator_ne(this: Ptr<Self>, other: Ptr<p10_input_iterators_Input>) -> bool {
        return ({ this.with(|__s| __s.p.clone()) } != { other.with(|__s| __s.p.clone()) });
    }
}
impl IteratorTraits for p10_input_iterators_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = Ptr<i32>;
    type IteratorCategory = InputIteratorTag;
}
pub fn test_4() {
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5])));
    constructions_0.with(|rc| *rc.borrow_mut() = 0);
    object!(v, (CxxVector<Foo>), |v| {
        DefaultConstructible::default_constructor((v.clone()));
        CxxVector::insert_iterators(
            (v.clone()).bind_lvalue(),
            CxxVector::end((v.clone()).bind_lvalue()),
            (p10_input_iterators_Input { p: src.decay() }),
            (p10_input_iterators_Input {
                p: src.decay().offset((5) as isize),
            }),
        );
    });
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v)
                == 1))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 4_usize).with(|__s| __s.v) == 5)
    );
    assert!((constructions_0.with(|rc| *rc.borrow()) == 5));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    return 0;
}
impl ConstructibleFrom<(LvalueRef<i32>,)> for Foo {
    fn construct(__return: Ptr<Foo>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Foo::constructor_1(__return.clone(), (args.read()));
    }
}
impl ConstructibleFrom<(LvalueRef<(Value<i32>, Value<i32>)>,)> for Foo {
    fn construct(__return: Ptr<Foo>, __args: (LvalueRef<(Value<i32>, Value<i32>)>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Foo::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Indirection<LvalueRef<Const<p10_input_iterators_Input>>> for p10_input_iterators_Input {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(__return: Ptr<LvalueRef<i32>>, a: LvalueRef<Const<p10_input_iterators_Input>>) {
        let a = a.as_pointer();
        __return.write(LvalueRef::bind(
            ({ p10_input_iterators_Input::operator_deref((a).clone()) }),
        ));
    }
}
impl PrefixIncrement<LvalueRef<p10_input_iterators_Input>> for p10_input_iterators_Input {
    type PrefixIncrementResult = LvalueRef<p10_input_iterators_Input>;
    fn prefix_increment(
        __return: Ptr<LvalueRef<p10_input_iterators_Input>>,
        a: LvalueRef<p10_input_iterators_Input>,
    ) {
        let a = a.as_pointer();
        __return.write(LvalueRef::bind(
            ({ p10_input_iterators_Input::operator_inc_2((a).clone()) }),
        ));
    }
}
impl PostfixIncrement<LvalueRef<p10_input_iterators_Input>> for p10_input_iterators_Input {
    type PostfixIncrementResult = p10_input_iterators_Input;
    fn postfix_increment(
        __return: Ptr<p10_input_iterators_Input>,
        a: LvalueRef<p10_input_iterators_Input>,
    ) {
        let a = a.as_pointer();
        __return.write(({ p10_input_iterators_Input::operator_post_inc_3((a).clone(), 0) }));
    }
}
impl
    Cpp17EqualityComparable<
        p10_input_iterators_Input,
        LvalueRef<Const<p10_input_iterators_Input>>,
        LvalueRef<Const<p10_input_iterators_Input>>,
    > for p10_input_iterators_Input
{
    type EqualResult = bool;
    fn equal(
        __return: Ptr<bool>,
        a: LvalueRef<Const<p10_input_iterators_Input>>,
        b: LvalueRef<Const<p10_input_iterators_Input>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ p10_input_iterators_Input::operator_eq((a).clone(), (b).clone()) }));
    }
    fn is_equal(
        a: LvalueRef<Const<p10_input_iterators_Input>>,
        b: LvalueRef<Const<p10_input_iterators_Input>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_0: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_0 = Rc::new(RefCell::new(
                            ({ p10_input_iterators_Input::operator_eq((a).clone(), (b).clone(),) })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_0.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl
    NotEqualComparable<
        p10_input_iterators_Input,
        LvalueRef<Const<p10_input_iterators_Input>>,
        LvalueRef<Const<p10_input_iterators_Input>>,
    > for p10_input_iterators_Input
{
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<bool>,
        a: LvalueRef<Const<p10_input_iterators_Input>>,
        b: LvalueRef<Const<p10_input_iterators_Input>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ p10_input_iterators_Input::operator_ne((a).clone(), (b).clone()) }));
    }
    fn is_not_equal(
        a: LvalueRef<Const<p10_input_iterators_Input>>,
        b: LvalueRef<Const<p10_input_iterators_Input>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_1: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_1 = Rc::new(RefCell::new(
                            ({ p10_input_iterators_Input::operator_ne((a).clone(), (b).clone(),) })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_1.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = constructions_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
