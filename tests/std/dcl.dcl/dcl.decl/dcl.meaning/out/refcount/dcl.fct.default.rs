extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static scaled_calls_0: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0_i32));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(scaled_calls_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static rate_1: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(1));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(rate_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn scaled_2(mut amount: i32) -> i32 {
    (*scaled_calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return (amount * 10);
}
pub fn total_3(mut base: i32) -> i32 {
    return base;
}
pub fn test_4() {
    rate_1.with(|rc| *rc.borrow_mut() = 2);
    {
        let mut rate: i32 = 3;
        assert!((({ total_3(({ scaled_2(rate_1.with(|rc| *rc.borrow()),) }),) }) == 20));
        assert!((scaled_calls_0.with(|rc| *rc.borrow()) == 1));
        assert!((rate == 3));
    }
    assert!((({ total_3(5,) }) == 5));
    assert!((scaled_calls_0.with(|rc| *rc.borrow()) == 1));
}
thread_local!(
    pub static next_ticket_calls_5: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0_i32));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(next_ticket_calls_5.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn next_ticket_6() -> i32 {
    return ((*(*next_ticket_calls_5.with(Value::clone).borrow_mut()).prefix_inc()) * 100);
}
pub fn issue_7(mut ticket: i32) -> i32 {
    return ticket;
}
pub fn test_8() {
    assert!((next_ticket_calls_5.with(|rc| *rc.borrow()) == 0));
    assert!((({ issue_7(({ next_ticket_6() }),) }) == 100));
    assert!((next_ticket_calls_5.with(|rc| *rc.borrow()) == 1));
    assert!((({ issue_7(7,) }) == 7));
    assert!((next_ticket_calls_5.with(|rc| *rc.borrow()) == 1));
    assert!((({ issue_7(({ next_ticket_6() }),) }) == 200));
    assert!((next_ticket_calls_5.with(|rc| *rc.borrow()) == 2));
}
thread_local!(
    pub static step_9: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(100));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(step_9.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static step_10: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(4));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(step_10.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct p9_static_member_hides_namespace_variable_HasStaticStep {
    #[offset(0)]
    pub total: i32,
}
impl p9_static_member_hides_namespace_variable_HasStaticStep {
    pub fn advance(this: Ptr<Self>, mut amount: i32) -> i32 {
        {
            field!(this, total).with_mut(|__v| *__v = *__v + amount)
        };
        return this.with(|__s| __s.total);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p9_static_member_hides_namespace_variable_HasStaticStep {
    fn default() -> Self {
        { p9_static_member_hides_namespace_variable_HasStaticStep { total: 1 } }
    }
}
pub fn test_11() {
    let object: Value<p9_static_member_hides_namespace_variable_HasStaticStep> = Rc::new(
        RefCell::new(<p9_static_member_hides_namespace_variable_HasStaticStep>::default()),
    );
    assert!(
        (({
            p9_static_member_hides_namespace_variable_HasStaticStep::advance(
                object.as_pointer(),
                step_10.with(|rc| *rc.borrow()),
            )
        }) == 5)
    );
    step_10.with(|rc| *rc.borrow_mut() = 6);
    assert!(
        (({
            p9_static_member_hides_namespace_variable_HasStaticStep::advance(
                object.as_pointer(),
                step_10.with(|rc| *rc.borrow()),
            )
        }) == 11)
    );
    assert!(
        (({
            p9_static_member_hides_namespace_variable_HasStaticStep::advance(object.as_pointer(), 2)
        }) == 13)
    );
    assert!((step_9.with(|rc| *rc.borrow()) == 100));
}
thread_local!(
    pub static defaults_evaluated_12: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0_i32));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(defaults_evaluated_12.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn count_default_13() -> i32 {
    return (*(*defaults_evaluated_12.with(Value::clone).borrow_mut()).prefix_inc());
}
pub fn combine_14(mut first: i32, mut second: i32) -> i32 {
    return ((first * 100) + second);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct p9_evaluated_each_time_called_Widget {
    #[offset(0)]
    pub id: i32,
}
impl p9_evaluated_each_time_called_Widget {
    pub fn constructor_1(this: Ptr<Self>, mut id: i32) {
        field!(this, id).write(id);
    }
}
impl Constructor<()> for p9_evaluated_each_time_called_Widget {
    fn constructor(this: Ptr<Self>, _: ()) {
        p9_evaluated_each_time_called_Widget::constructor_1(this.clone(), ({ count_default_13() }));
    }
}
thread_local!(
    static base_15: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(10));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(base_15.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub type anon_16 = u32;
pub const anon_16_kBonus: anon_16 = 5;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct p9_evaluated_each_time_called_Account {
    #[offset(0)]
    pub balance: i32,
}
impl p9_evaluated_each_time_called_Account {
    fn twice(mut value: i32) -> i32 {
        return (2 * value);
    }
    pub fn deposit(this: Ptr<Self>, mut amount: i32) -> i32 {
        {
            field!(this, balance).with_mut(|__v| *__v = *__v + amount)
        };
        return this.with(|__s| __s.balance);
    }
    pub fn set_base(mut value: i32) {
        base_15.with(|rc| *rc.borrow_mut() = value);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p9_evaluated_each_time_called_Account {
    fn default() -> Self {
        { p9_evaluated_each_time_called_Account { balance: 0 } }
    }
}
pub fn test_17() {
    defaults_evaluated_12.with(|rc| *rc.borrow_mut() = 0);
    assert!((({ combine_14(1, ({ count_default_13() }),) }) == 101));
    assert!((({ combine_14(2, ({ count_default_13() }),) }) == 202));
    assert!((({ combine_14(3, 9,) }) == 309));
    assert!((defaults_evaluated_12.with(|rc| *rc.borrow()) == 2));
    let mut first: i32 = 0;
    assert!((({ combine_14((*first.prefix_inc()), ({ count_default_13() }),) }) == 103));
    assert!((first == 1));
    assert!((defaults_evaluated_12.with(|rc| *rc.borrow()) == 3));
    object!(
        a,
        p9_evaluated_each_time_called_Widget::constructor_1(({ count_default_13() }))
    );
    object!(b, p9_evaluated_each_time_called_Widget::constructor_1(40));
    object!(
        c,
        p9_evaluated_each_time_called_Widget::constructor_1(({ count_default_13() }))
    );
    assert!(({ (*a.borrow()).id } == 4));
    assert!(({ (*b.borrow()).id } == 40));
    assert!(({ (*c.borrow()).id } == 5));
    assert!((defaults_evaluated_12.with(|rc| *rc.borrow()) == 5));
    let account: Value<p9_evaluated_each_time_called_Account> = Rc::new(RefCell::new(
        <p9_evaluated_each_time_called_Account>::default(),
    ));
    assert!(
        (({
            p9_evaluated_each_time_called_Account::deposit(
                account.as_pointer(),
                (({
                    p9_evaluated_each_time_called_Account::twice(base_15.with(|rc| *rc.borrow()))
                }) + (anon_16_kBonus as i32)),
            )
        }) == 25)
    );
    ({ p9_evaluated_each_time_called_Account::set_base(1) });
    assert!(
        (({
            p9_evaluated_each_time_called_Account::deposit(
                account.as_pointer(),
                (({
                    p9_evaluated_each_time_called_Account::twice(base_15.with(|rc| *rc.borrow()))
                }) + (anon_16_kBonus as i32)),
            )
        }) == 32)
    );
    assert!((({ p9_evaluated_each_time_called_Account::deposit(account.as_pointer(), 3,) }) == 35));
}
pub fn add_18(mut a: i32, mut b: i32) -> i32 {
    return (a + b);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p9_not_part_of_the_type_Scale {}
impl p9_not_part_of_the_type_Scale {
    pub fn times(mut a: i32, mut b: i32) -> i32 {
        return (a * b);
    }
}
pub fn descending_19(a: Ptr<i32>, b: Ptr<i32>) -> bool {
    return ({ (a.read()) } > { (b.read()) });
}
pub fn test_20() {
    let mut p: FnPtr<fn(i32, i32) -> i32> = FnPtr::<fn(i32, i32) -> i32>::new(add_18);
    let mut q: FnPtr<fn(i32, i32) -> i32> = (FnPtr::<fn(i32, i32) -> i32>::new(add_18));
    assert!(({ (p).clone() } == { (q).clone() }));
    assert!((({ p.call(1, 5,) }) == 6));
    assert!((({ q.call(2, 5,) }) == 7));
    assert!((({ add_18(1, 2,) }) == 3));
    let mut s: FnPtr<fn(i32, i32) -> i32> =
        (FnPtr::<fn(i32, i32) -> i32>::new(p9_not_part_of_the_type_Scale::times));
    assert!((({ s.call(2, 5,) }) == 10));
    assert!((({ p9_not_part_of_the_type_Scale::times(2, 3,) }) == 6));
    object!(values, CxxVector<i32>, |values| {
        temporary!(__tmp_1: Value<Box<[ i32 ]> >  = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::constructor(
            (values.clone()),
            ((temporary!(
                __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([3, -1_i32, 4, 1, 5,]))))
                        .decay(),
                    5
                )))
            ))
            .bind_parameter_object(),),
        )
    });
    {
        let __first: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
            (values.as_pointer()).bind_lvalue(),
        )));
        let __last: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::end(
            (values.as_pointer()).bind_lvalue(),
        )));
        let __distance: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __distance.as_pointer(),
            __last.as_pointer().bind_lvalue_const(),
            __first.as_pointer().bind_lvalue_const(),
        );
        let __n: isize = __distance.as_pointer().read();
        let __at = |__i: isize| -> Ptr<i32> {
            let __index: Value<isize> = Rc::new(RefCell::new(__i));
            Subscripting::subscripting(
                __first.as_pointer().bind_lvalue_const(),
                __index.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x);
            let __b = __at(__y);
            if descending_19.call(__a.clone(), __b.clone()) {
                std::cmp::Ordering::Less
            } else if descending_19.call(__b, __a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        reorder(__order, __at);
    };
    assert!(((CxxVector::element((values.as_pointer()).bind_lvalue(), 0_usize).read()) == 5));
    assert!(((CxxVector::element((values.as_pointer()).bind_lvalue(), 1_usize).read()) == 4));
    assert!(((CxxVector::element((values.as_pointer()).bind_lvalue(), 2_usize).read()) == 3));
    assert!(((CxxVector::element((values.as_pointer()).bind_lvalue(), 3_usize).read()) == 1));
    assert!(((CxxVector::element((values.as_pointer()).bind_lvalue(), 4_usize).read()) == -1_i32));
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_2 = Rc::new(RefCell::new(1)));
                temporary!(__tmp_3 = Rc::new(RefCell::new(0)));
                descending_19(__tmp_2.as_pointer(), __tmp_3.as_pointer())
            })
        )
    };
    {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            !({
                temporary!(__tmp_4 = Rc::new(RefCell::new(-1_i32)));
                temporary!(__tmp_5 = Rc::new(RefCell::new(0)));
                descending_19(__tmp_4.as_pointer(), __tmp_5.as_pointer())
            })
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_4() });
    ({ test_8() });
    ({ test_11() });
    ({ test_17() });
    ({ test_20() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = scaled_calls_0.with(|_| ());
    let _ = rate_1.with(|_| ());
    let _ = next_ticket_calls_5.with(|_| ());
    let _ = step_9.with(|_| ());
    let _ = step_10.with(|_| ());
    let _ = defaults_evaluated_12.with(|_| ());
    let _ = base_15.with(|_| ());
}
