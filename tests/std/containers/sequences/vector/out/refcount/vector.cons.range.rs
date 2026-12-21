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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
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
        field!(this, v).write(
            (({ (*kv.upgrade().deref()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read()),
        );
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
        temporary!(__tmp_0: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v.clone()), ());
            let __pos: Value<RandomAccessIterator<Foo>> =
                Rc::new(RefCell::new(CxxVector::end((v.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_0 = Rc::new(RefCell::new(src.decay())))).bind_parameter_object(),
                (temporary!(__tmp_1 = Rc::new(RefCell::new(src.decay().offset((5) as isize)))))
                    .bind_parameter_object(),
            );
        }
    });
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 5))
    );
    assert!((constructions_0.with(|rc| *rc.borrow()) == 5));
    assert!((moves_1.with(|rc| *rc.borrow()) == 0));
}
pub fn test_3() {
    let src: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_src = std::mem::DropGuard::new(src.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        let k: Value<i32> = Rc::new(RefCell::new(1));
        'loop_: while ((*k.borrow()) <= 5) {
            'for_body: {
                let __rhs = ((*k.borrow()) * 10);
                ({ (*src.borrow_mut()).subscript((k.as_pointer()), || 0_i32) })
                    .as_pointer()
                    .write(__rhs);
            }
            (*k.borrow_mut()).prefix_inc();
        }
    }
    constructions_0.with(|rc| *rc.borrow_mut() = 0);
    moves_1.with(|rc| *rc.borrow_mut() = 0);
    object!(v, (CxxVector<Foo>), |v| {
        temporary!(__tmp_2: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v.clone()), ());
            let __pos: Value<RandomAccessIterator<Foo>> =
                Rc::new(RefCell::new(CxxVector::end((v.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_2,
                    (__tmp_2.as_pointer()).write(
                        (src.as_pointer())
                            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin())
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_3,
                    (__tmp_3.as_pointer()).write(
                        (src.as_pointer())
                            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end())
                    )
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 10))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 50))
    );
    assert!((constructions_0.with(|rc| *rc.borrow()) == 5));
    assert!((moves_1.with(|rc| *rc.borrow()) == 0));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p10_input_iterators_Input {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl p10_input_iterators_Input {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.p.clone()));
    }
    pub fn operator_inc_2(this: LvalueRef<Self>) -> LvalueRef<p10_input_iterators_Input> {
        let this = this.as_pointer();
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_3(this: LvalueRef<Self>, mut _a0: i32) -> p10_input_iterators_Input {
        let this = this.as_pointer();
        let mut old: p10_input_iterators_Input = (*this.upgrade().deref()).clone();
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return old;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p10_input_iterators_Input>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.p.clone()) } == { other.with(|__s| __s.p.clone()) });
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p10_input_iterators_Input>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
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
        temporary!(__tmp_4: Value<p10_input_iterators_Input > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<p10_input_iterators_Input > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v.clone()), ());
            let __pos: Value<RandomAccessIterator<Foo>> =
                Rc::new(RefCell::new(CxxVector::end((v.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_4 = Rc::new(RefCell::new(p10_input_iterators_Input { p: src.decay() }))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_5 = Rc::new(RefCell::new(p10_input_iterators_Input {
                        p: src.decay().offset((5) as isize),
                    }))
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 5))
    );
    assert!((constructions_0.with(|rc| *rc.borrow()) == 5));
}
thread_local!(
    pub static live_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct p10_non_trivial_input_iterators_Input {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl p10_non_trivial_input_iterators_Input {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, p).write((p).clone());
        (*live_5.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p10_non_trivial_input_iterators_Input>>,
    ) {
        let other = other.as_pointer();
        field!(this, p).write(other.with(|__s| __s.p.clone()));
        (*live_5.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.p.clone()));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<p10_non_trivial_input_iterators_Input> {
        let this = this.as_pointer();
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        __return: Ptr<p10_non_trivial_input_iterators_Input>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        object!(
            old,
            p10_non_trivial_input_iterators_Input::constructor_2(LvalueRef::bind((this).clone()))
        );
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        p10_non_trivial_input_iterators_Input::constructor_2(
            __return.clone(),
            LvalueRef::bind(old.as_pointer()),
        );
        return;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p10_non_trivial_input_iterators_Input>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.p.clone()) } == { other.with(|__s| __s.p.clone()) });
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p10_non_trivial_input_iterators_Input>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.p.clone()) } != { other.with(|__s| __s.p.clone()) });
    }
}
impl Destructible for p10_non_trivial_input_iterators_Input {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*live_5.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
impl IteratorTraits for p10_non_trivial_input_iterators_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = Ptr<i32>;
    type IteratorCategory = InputIteratorTag;
}
pub fn test_6() {
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    object!(
        first,
        p10_non_trivial_input_iterators_Input::constructor_1(src.decay())
    );
    object!(
        last,
        p10_non_trivial_input_iterators_Input::constructor_1(src.decay().offset((3) as isize))
    );
    object!(v, (CxxVector<Foo>), |v| {
        temporary!(__tmp_6: Value<p10_non_trivial_input_iterators_Input > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<p10_non_trivial_input_iterators_Input > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v.clone()), ());
            let __pos: Value<RandomAccessIterator<Foo>> =
                Rc::new(RefCell::new(CxxVector::end((v.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_6,
                    p10_non_trivial_input_iterators_Input::constructor_2(
                        __tmp_6.as_pointer(),
                        LvalueRef::bind(first.as_pointer())
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_7,
                    p10_non_trivial_input_iterators_Input::constructor_2(
                        __tmp_7.as_pointer(),
                        LvalueRef::bind(last.as_pointer())
                    )
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 3))
    );
    assert!(
        (({ { (*first.borrow()).p.clone() } } == { src.decay() })
            && ({ { (*last.borrow()).p.clone() } } == { src.decay().offset((3) as isize) }))
    );
    assert!((live_5.with(|rc| *rc.borrow()) == 2));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    ({ test_6() });
    return 0;
}
impl Constructor<(LvalueRef<i32>,)> for Foo {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Foo::constructor_1(__return.clone(), (args.read()));
    }
}
impl Constructor<(LvalueRef<(Value<i32>, Value<i32>)>,)> for Foo {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<(Value<i32>, Value<i32>)>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Foo::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Foo {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Foo::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Swappable for p10_input_iterators_Input {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue())
    }
}
impl Indirection<LvalueRef<Const<Self>>> for p10_input_iterators_Input {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for p10_input_iterators_Input {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_2(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for p10_input_iterators_Input {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_3(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for p10_non_trivial_input_iterators_Input {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue())
    }
}
impl Indirection<LvalueRef<Const<Self>>> for p10_non_trivial_input_iterators_Input {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for p10_non_trivial_input_iterators_Input {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for p10_non_trivial_input_iterators_Input {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        Self::operator_post_inc_7(LvalueRef::bind((a).clone()), __return.clone(), 0);
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p10_input_iterators_Input
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p10_input_iterators_Input
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_ne(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p10_non_trivial_input_iterators_Input
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p10_non_trivial_input_iterators_Input
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_ne(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p10_input_iterators_Input {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p10_non_trivial_input_iterators_Input {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p10_non_trivial_input_iterators_Input::constructor_2(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for p10_input_iterators_Input {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p10_non_trivial_input_iterators_Input {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p10_non_trivial_input_iterators_Input::constructor_2(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = constructions_0.with(|_| ());
    let _ = moves_1.with(|_| ());
    let _ = live_5.with(|_| ());
}
