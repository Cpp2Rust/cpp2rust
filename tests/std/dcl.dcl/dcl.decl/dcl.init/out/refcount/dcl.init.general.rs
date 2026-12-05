extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct p6_1_zero_initialized_pointer_to_member_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct p6_1_zero_initialized_pointer_to_member_HoldsSelector {
    #[offset(0)]
    #[byte_size(8)]
    pub selector: isize,
}
impl Default for p6_1_zero_initialized_pointer_to_member_HoldsSelector {
    fn default() -> Self {
        { p6_1_zero_initialized_pointer_to_member_HoldsSelector { selector: -1_isize } }
    }
}
thread_local!(
    pub static static_pm_0: Value<isize> = Rc::new(RefCell::new(-1_isize));
);
pub fn test_1() {
    assert!(((static_pm_0.with(|rc| *rc.borrow())) == -1_isize));
    assert!(
        (static_pm_0.with(|rc| *rc.borrow())
            != (offset_of_field!(p6_1_zero_initialized_pointer_to_member_HasTwoInts, first)
                as isize))
    );
    let mut value_initialized: isize = -1_isize;
    assert!(((value_initialized) == -1_isize));
    assert!(
        (value_initialized
            != (offset_of_field!(p6_1_zero_initialized_pointer_to_member_HasTwoInts, first)
                as isize))
    );
    let mut holder: p6_1_zero_initialized_pointer_to_member_HoldsSelector =
        <p6_1_zero_initialized_pointer_to_member_HoldsSelector>::default();
    assert!(((holder.selector) == -1_isize));
    assert!(
        (holder.selector
            != (offset_of_field!(p6_1_zero_initialized_pointer_to_member_HasTwoInts, first)
                as isize))
    );
}
pub type p6_1_zero_initialized_scalars_Color = i32;
pub const p6_1_zero_initialized_scalars_Color_red: p6_1_zero_initialized_scalars_Color = 1;
pub const p6_1_zero_initialized_scalars_Color_green: p6_1_zero_initialized_scalars_Color = 2;
thread_local!(
    pub static static_int_2: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static static_double_3: Value<f64> = Rc::new(RefCell::new(0_f64));
);
thread_local!(
    pub static static_bool_4: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static static_char_5: Value<i8> = Rc::new(RefCell::new(0_i8));
);
thread_local!(
    pub static static_pointer_6: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
);
thread_local!(
    pub static static_enum_7: Value<p6_1_zero_initialized_scalars_Color> =
        <Value<p6_1_zero_initialized_scalars_Color>>::default();
);
thread_local!(
    pub static static_function_pointer_8: Value<FnPtr<fn()>> =
        Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
thread_local!(
    pub static thread_local_long_9: Value<i64> = Rc::new(RefCell::new(0_i64));
);
pub fn next_count_10() -> i32 {
    return (*(*counter_11.with(Value::clone).borrow_mut()).prefix_inc());
}
pub fn test_12() {
    assert!((static_int_2.with(|rc| *rc.borrow()) == 0));
    assert!((static_double_3.with(|rc| *rc.borrow()) == 0_f64));
    assert!(!(static_bool_4.with(|rc| *rc.borrow())));
    assert!(((static_char_5.with(|rc| *rc.borrow()) as i32) == (('\0' as i8) as i32)));
    assert!(({ (*static_pointer_6.with(Value::clone).borrow()).is_null() }));
    assert!(
        (static_enum_7.with(|rc| *rc.borrow()) == ((0) as p6_1_zero_initialized_scalars_Color))
    );
    assert!((static_enum_7.with(|rc| *rc.borrow()) != p6_1_zero_initialized_scalars_Color_red));
    assert!(({ (*static_function_pointer_8.with(Value::clone).borrow()).is_null() }));
    assert!((thread_local_long_9.with(|rc| *rc.borrow()) == 0_i64));
    assert!((({ next_count_10() }) == 1));
    assert!((({ next_count_10() }) == 2));
    let mut value_int: i32 = 0_i32;
    let mut value_double: f64 = 0_f64;
    let mut value_pointer: Ptr<i32> = Ptr::<i32>::null();
    assert!((value_int == 0));
    assert!((value_double == 0_f64));
    assert!((value_pointer).is_null());
    let mut heap_int: Ptr<i32> = Ptr::alloc(0_i32);
    assert!(((heap_int.read()) == 0));
    heap_int.delete();
}
thread_local!(
    static counter_11: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(24)]
pub struct p6_2_zero_initialized_class_Inner {
    #[offset(0)]
    pub number: i32,
    #[offset(8)]
    pub real: f64,
    #[offset(16)]
    #[byte_size(8)]
    pub pointer: Ptr<i32>,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(96)]
pub struct p6_2_zero_initialized_class_Outer {
    #[offset(0)]
    pub letter: i8,
    #[offset(8)]
    #[byte_size(24)]
    pub inner: p6_2_zero_initialized_class_Inner,
    #[offset(32)]
    #[byte_size(12)]
    #[array_len(3)]
    pub numbers: Box<[i32]>,
    #[offset(48)]
    #[byte_size(48)]
    #[array_len(2)]
    pub inners: Box<[p6_2_zero_initialized_class_Inner]>,
}
impl Default for p6_2_zero_initialized_class_Outer {
    fn default() -> Self {
        {
            p6_2_zero_initialized_class_Outer {
                letter: 0_i8,
                inner: <p6_2_zero_initialized_class_Inner>::default(),
                numbers: (0..3).map(|_| 0_i32).collect::<Box<[i32]>>(),
                inners: (0..2)
                    .map(|_| <p6_2_zero_initialized_class_Inner>::default())
                    .collect::<Box<[p6_2_zero_initialized_class_Inner]>>(),
            }
        }
    }
}
thread_local!(
    pub static static_outer_13: Value<p6_2_zero_initialized_class_Outer> =
        Rc::new(RefCell::new(<p6_2_zero_initialized_class_Outer>::default()));
);
pub fn check_14(outer: Ptr<p6_2_zero_initialized_class_Outer>) {
    assert!(((outer.with(|__s| __s.letter) as i32) == (('\0' as i8) as i32)));
    assert!((outer.with(|__s| __s.inner.number) == 0));
    assert!((outer.with(|__s| __s.inner.real) == 0_f64));
    assert!((outer.with(|__s| __s.inner.pointer.clone())).is_null());
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                assert!(((array_elem!(outer, numbers, i).read()) == 0));
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                assert!((array_elem!(outer, inners, i).with(|__s| __s.number) == 0));
                assert!((array_elem!(outer, inners, i).with(|__s| __s.real) == 0_f64));
                assert!((array_elem!(outer, inners, i).with(|__s| __s.pointer.clone())).is_null());
            }
            i.prefix_inc();
        }
    }
}
pub fn test_15() {
    ({ check_14(static_outer_13.with(|v| v.as_pointer())) });
    let value_outer: Value<p6_2_zero_initialized_class_Outer> =
        Rc::new(RefCell::new(<p6_2_zero_initialized_class_Outer>::default()));
    ({ check_14(value_outer.as_pointer()) });
    let mut heap_outer: Ptr<p6_2_zero_initialized_class_Outer> =
        Ptr::alloc(<p6_2_zero_initialized_class_Outer>::default());
    ({ check_14((heap_outer).clone()) });
    heap_outer.delete();
}
#[derive(
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    ByteRepr,
    Clone,
    ZeroInitialization,
)]
#[byte_size(8)]
pub struct p6_3_zero_initialized_union_Number {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl p6_3_zero_initialized_union_Number {
    pub fn integer(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn bytes(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
impl Default for p6_3_zero_initialized_union_Number {
    fn default() -> Self {
        p6_3_zero_initialized_union_Number {
            __bytes: Box::from([0u8; 8]),
        }
    }
}
thread_local!(
    pub static static_number_16: Value<p6_3_zero_initialized_union_Number> =
        Rc::new(RefCell::new(<p6_3_zero_initialized_union_Number>::default()));
);
pub fn test_17() {
    assert!(
        ((p6_3_zero_initialized_union_Number::integer(static_number_16.with(|v| v.as_pointer()))
            .read())
            == 0)
    );
    let value_number: Value<p6_3_zero_initialized_union_Number> =
        Rc::new(RefCell::new(<p6_3_zero_initialized_union_Number>::default()));
    assert!(((p6_3_zero_initialized_union_Number::integer(value_number.as_pointer()).read()) == 0));
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct p6_4_zero_initialized_array_Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
thread_local!(
    pub static static_numbers_18: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static static_matrix_19: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
    ));
);
thread_local!(
    pub static static_pairs_20: Value<Box<[p6_4_zero_initialized_array_Pair]>> =
        Rc::new(RefCell::new(
            (0..2)
                .map(|_| <p6_4_zero_initialized_array_Pair>::default())
                .collect::<Box<[p6_4_zero_initialized_array_Pair]>>(),
        ));
);
pub fn test_21() {
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                assert!(
                    (({
                        let __idx0 = (i) as usize;
                        static_numbers_18.with(|rc| rc.borrow()[__idx0])
                    }) == 0)
                );
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < 3) {
                        'for_body: {
                            assert!(
                                (({
                                    let __idx0 = (i) as usize;
                                    let __idx1 = (j) as usize;
                                    static_matrix_19.with(|rc| rc.borrow()[__idx0][__idx1])
                                }) == 0)
                            );
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                assert!(
                    ({
                        ({
                            let __idx0 = (i) as usize;
                            static_pairs_20.with(|rc| rc.borrow()[__idx0])
                        })
                        .first
                    } == 0)
                );
                assert!(
                    ({
                        ({
                            let __idx0 = (i) as usize;
                            static_pairs_20.with(|rc| rc.borrow()[__idx0])
                        })
                        .second
                    } == 0)
                );
            }
            i.prefix_inc();
        }
    }
    let mut heap_numbers: Ptr<i32> =
        Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>());
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                assert!(((elem!(heap_numbers, i).read()) == 0));
            }
            i.prefix_inc();
        }
    }
    heap_numbers.delete();
}
thread_local!(
    pub static constructed_22: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    Destructible,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<p7_2_default_initialized_array_S >>)]
#[byte_size(4)]
pub struct p7_2_default_initialized_array_S {
    #[offset(0)]
    pub value: i32,
}
impl p7_2_default_initialized_array_S {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(7);
        (*constructed_22.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p7_2_default_initialized_array_S>>,
    ) {
        let other = other.as_pointer();
        field!(this, value).write((other.with(|__s| __s.value) + 100));
        (*constructed_22.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Default for p7_2_default_initialized_array_S {
    fn default() -> Self {
        {
            {
                let __v: Value<p7_2_default_initialized_array_S> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                p7_2_default_initialized_array_S::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct p7_2_default_initialized_array_WithArray {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub items: Box<[p7_2_default_initialized_array_S]>,
}
impl p7_2_default_initialized_array_WithArray {
    pub fn constructor_1(this: Ptr<Self>) {
        for __tmp_0 in 0..2 {
            p7_2_default_initialized_array_S::constructor_1(
                field_ptr!(this, items).decay().offset(__tmp_0),
            );
        }
    }
}
impl Default for p7_2_default_initialized_array_WithArray {
    fn default() -> Self {
        {
            p7_2_default_initialized_array_WithArray {
                items: (0..2)
                    .map(|_| <p7_2_default_initialized_array_S>::default())
                    .collect::<Box<[p7_2_default_initialized_array_S]>>(),
            }
        }
    }
}
pub fn test_23() {
    let items: Value<Box<[p7_2_default_initialized_array_S]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    for __tmp_1 in 0..3 {
        p7_2_default_initialized_array_S::constructor_1(items.as_pointer().decay().offset(__tmp_1));
    }
    assert!(({ (*items.borrow())[(0) as usize].value } == 7));
    assert!(({ (*items.borrow())[(2) as usize].value } == 7));
    let grid: Value<Box<[Box<[p7_2_default_initialized_array_S]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| (0..3).map(|_| ZeroInitialization::zero_init()).collect())
            .collect(),
    ));
    for __tmp_2 in 0..2 {
        for __tmp_3 in 0..3 {
            p7_2_default_initialized_array_S::constructor_1(
                grid.as_pointer()
                    .decay()
                    .offset(__tmp_2)
                    .decay()
                    .offset(__tmp_3),
            );
        }
    }
    assert!(({ (*grid.borrow())[(0) as usize][(0) as usize].value } == 7));
    assert!(({ (*grid.borrow())[(1) as usize][(2) as usize].value } == 7));
    object!(
        holder,
        p7_2_default_initialized_array_WithArray::constructor_1()
    );
    assert!((array_elem!(holder.as_pointer(), items, 1).with(|__s| __s.value) == 7));
    let mut allocated: Ptr<p7_2_default_initialized_array_S> = Ptr::alloc_array(
        (0..2_usize)
            .map(|_| <p7_2_default_initialized_array_S>::default())
            .collect::<Box<[p7_2_default_initialized_array_S]>>(),
    );
    assert!((elem!(allocated, 1).with(|__s| __s.value) == 7));
    allocated.delete();
    assert!((constructed_22.with(|rc| *rc.borrow()) == 13));
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct p9_1_2_zero_then_default_initialized_WithDefaultMember {
    #[offset(0)]
    pub zeroed: i32,
    #[offset(4)]
    pub five: i32,
}
impl p9_1_2_zero_then_default_initialized_WithDefaultMember {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, zeroed).write(0_i32);
        field!(this, five).write(5);
    }
}
impl Default for p9_1_2_zero_then_default_initialized_WithDefaultMember {
    fn default() -> Self {
        {
            p9_1_2_zero_then_default_initialized_WithDefaultMember {
                zeroed: 0_i32,
                five: 5,
            }
        }
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct p9_1_2_zero_then_default_initialized_LeavesMemberAlone {
    #[offset(0)]
    pub untouched: i32,
}
impl p9_1_2_zero_then_default_initialized_LeavesMemberAlone {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, untouched).write(0_i32);
    }
}
impl Default for p9_1_2_zero_then_default_initialized_LeavesMemberAlone {
    fn default() -> Self {
        {
            {
                let __v: Value<p9_1_2_zero_then_default_initialized_LeavesMemberAlone> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                p9_1_2_zero_then_default_initialized_LeavesMemberAlone::constructor_1(
                    __v.as_pointer(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone {
    #[offset(0)]
    pub number: i32,
    #[offset(4)]
    #[byte_size(4)]
    pub member: p9_1_2_zero_then_default_initialized_LeavesMemberAlone,
}
impl p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, number).write(0_i32);
        p9_1_2_zero_then_default_initialized_LeavesMemberAlone::constructor_1(field_ptr!(
            this, member
        ));
    }
}
pub fn test_24() {
    object!(
        value,
        p9_1_2_zero_then_default_initialized_WithDefaultMember::constructor_1()
    );
    assert!(({ (*value.borrow()).zeroed } == 0));
    assert!(({ (*value.borrow()).five } == 5));
    let mut heap: Ptr<p9_1_2_zero_then_default_initialized_WithDefaultMember> = {
        let __p = Ptr::alloc(<p9_1_2_zero_then_default_initialized_WithDefaultMember>::zero_init());
        p9_1_2_zero_then_default_initialized_WithDefaultMember::constructor_1(__p.clone());
        __p
    };
    assert!((heap.with(|__s| __s.zeroed) == 0));
    assert!((heap.with(|__s| __s.five) == 5));
    heap.delete();
    object!(
        holder,
        p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone::constructor_1()
    );
    assert!(({ (*holder.borrow()).number } == 0));
    assert!(({ (*holder.borrow()).member.untouched } == 0));
    let mut heap_holder: Ptr<p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone> = {
        let __p =
            Ptr::alloc(<p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone>::zero_init());
        p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone::constructor_1(__p.clone());
        __p
    };
    assert!((heap_holder.with(|__s| __s.number) == 0));
    assert!((heap_holder.with(|__s| __s.member.untouched) == 0));
    heap_holder.delete();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_12() });
    ({ test_15() });
    ({ test_17() });
    ({ test_21() });
    ({ test_23() });
    ({ test_24() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = static_pm_0.with(|_| ());
    let _ = static_int_2.with(|_| ());
    let _ = static_double_3.with(|_| ());
    let _ = static_bool_4.with(|_| ());
    let _ = static_char_5.with(|_| ());
    let _ = static_pointer_6.with(|_| ());
    let _ = static_enum_7.with(|_| ());
    let _ = static_function_pointer_8.with(|_| ());
    let _ = thread_local_long_9.with(|_| ());
    let _ = static_outer_13.with(|_| ());
    let _ = static_number_16.with(|_| ());
    let _ = static_numbers_18.with(|_| ());
    let _ = static_matrix_19.with(|_| ());
    let _ = static_pairs_20.with(|_| ());
    let _ = constructed_22.with(|_| ());
}
