#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct X {
    pub v: i32,
}
pub unsafe fn operator_eq_0(mut a: X, mut b: X) -> i32 {
    return if ((a.v) == (b.v)) { 2 } else { 0 };
}
pub unsafe fn operator_ne_1(mut a: X, mut b: X) -> i32 {
    return if ((a.v) != (b.v)) { 3 } else { 0 };
}
pub unsafe fn operator_lt_2(mut a: X, mut b: X) -> i32 {
    return if ((a.v) < (b.v)) { 4 } else { 0 };
}
pub unsafe fn operator_gt_3(mut a: X, mut b: X) -> i32 {
    return if ((a.v) > (b.v)) { 5 } else { 0 };
}
pub unsafe fn operator_le_4(mut a: X, mut b: X) -> i32 {
    return if ((a.v) <= (b.v)) { 6 } else { 0 };
}
pub unsafe fn operator_ge_5(mut a: X, mut b: X) -> i32 {
    return if ((a.v) >= (b.v)) { 7 } else { 0 };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Result {
    pub r: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Custom {
    pub v: i32,
}
impl Custom {
    pub unsafe fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Custom>>,
    ) -> Result {
        let this = (self.as_ptr() as *const Custom);
        let o = (o.as_ptr() as *const Custom);
        return Result {
            r: (((*this).v) - ((*o).v)),
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Mixed {
    pub v: i32,
}
impl Mixed {
    pub unsafe fn operator_cmp(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<Mixed>>) -> Result {
        let this = (self.as_ptr() as *const Mixed);
        let o = (o.as_ptr() as *const Mixed);
        return Result {
            r: (((*this).v) - ((*o).v)),
        };
    }
    pub unsafe fn operator_lt(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<Mixed>>) -> i32 {
        let this = (self.as_ptr() as *const Mixed);
        let o = (o.as_ptr() as *const Mixed);
        return if (((*this).v) < ((*o).v)) { 8 } else { 0 };
    }
    pub unsafe fn operator_eq(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<Mixed>>) -> i32 {
        let this = (self.as_ptr() as *const Mixed);
        let o = (o.as_ptr() as *const Mixed);
        return if (((*this).v) == ((*o).v)) { 9 } else { 0 };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct MyBool {
    pub value: bool,
}
impl MyBool {
    pub unsafe fn constructor_1(self: *mut Self, mut v: bool) {
        (&raw mut (*self).value).write(v);
    }
    pub unsafe fn to_bool(self: LvalueRef<Const<Self>>) -> bool {
        let this = (self.as_ptr() as *const MyBool);
        return (*this).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Boolish {
    pub v: i32,
}
pub unsafe fn operator_eq_6(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let mut __v: MyBool = ZeroInitialization::zero_init();
        MyBool::constructor_1(&raw mut __v, ((a.v) == (b.v)));
        __v
    };
}
pub unsafe fn operator_lt_7(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let mut __v: MyBool = ZeroInitialization::zero_init();
        MyBool::constructor_1(&raw mut __v, ((a.v) < (b.v)));
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct RefBool {
    pub value: bool,
}
impl RefBool {
    pub unsafe fn constructor_1(self: *mut Self, mut v: bool) {
        (&raw mut (*self).value).write(v);
    }
    pub unsafe fn to_bool(self: LvalueRef<Const<Self>>) -> bool {
        let this = (self.as_ptr() as *const RefBool);
        return (*this).value;
    }
}
pub static mut ref_true_8: std::cell::LazyCell<RefBool> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RefBool = ZeroInitialization::zero_init();
        RefBool::constructor_1(&raw mut __v, true);
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct RefInt {
    pub v: i32,
}
impl RefInt {
    pub unsafe fn operator_eq(
        self: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<RefInt>>,
    ) -> LvalueRef<RefBool> {
        let this = (self.as_ptr() as *const RefInt);
        let _a0 = (_a0.as_ptr() as *const RefInt);
        return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ref_true_8)));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: X = X { v: 1 };
    let mut b: X = X { v: 2 };
    let mut c: X = X { v: 1 };
    assert!(
        (({
            let _a: X = a;
            operator_eq_0(_a, c)
        }) == (2))
    );
    assert!(
        (({
            let _a: X = a;
            operator_eq_0(_a, b)
        }) == (0))
    );
    assert!(
        (({
            let _a: X = a;
            operator_ne_1(_a, b)
        }) == (3))
    );
    assert!(
        (({
            let _a: X = a;
            operator_lt_2(_a, b)
        }) == (4))
    );
    assert!(
        (({
            let _a: X = b;
            operator_gt_3(_a, a)
        }) == (5))
    );
    assert!(
        (({
            let _a: X = a;
            operator_le_4(_a, c)
        }) == (6))
    );
    assert!(
        (({
            let _a: X = a;
            operator_ge_5(_a, c)
        }) == (7))
    );
    let mut xs: [X; 3] = [X { v: 3 }, X { v: 1 }, X { v: 2 }];
    {
        temporary!(__tmp_0: *mut X = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *mut X = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_0 = xs.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_1 = xs.as_mut_ptr().offset((3) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut X {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const X;
                let __b = __at(__y) as *const X;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    assert!(
        ((((xs[(0) as usize].v) == (1)) && ((xs[(1) as usize].v) == (2)))
            && ((xs[(2) as usize].v) == (3)))
    );
    let mut p: Custom = Custom { v: 5 };
    let mut q: Custom = Custom { v: 2 };
    let mut r: Result = (&raw const p)
        .bind_lvalue_const()
        .operator_cmp(LvalueRef::bind(&q));
    assert!(((r.r) == (3)));
    let mut m: Mixed = Mixed { v: 4 };
    let mut n: Mixed = Mixed { v: 4 };
    assert!(
        (((&raw const m)
            .bind_lvalue_const()
            .operator_eq(LvalueRef::bind(&n),))
            == (9))
    );
    assert!(
        ((((&raw const m)
            .bind_lvalue_const()
            .operator_cmp(LvalueRef::bind(&n),))
        .r) == (0))
    );
    let mut ms: [Mixed; 3] = [Mixed { v: 6 }, Mixed { v: 4 }, Mixed { v: 5 }];
    {
        temporary!(__tmp_2: *mut Mixed = ZeroInitialization::zero_init());
        temporary!(__tmp_3: *mut Mixed = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_2 = ms.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_3 = ms.as_mut_ptr().offset((3) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Mixed {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Mixed;
                let __b = __at(__y) as *const Mixed;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    assert!(
        ((((ms[(0) as usize].v) == (4)) && ((ms[(1) as usize].v) == (5)))
            && ((ms[(2) as usize].v) == (6)))
    );
    assert!(
        (({
            let _o: *const Mixed = &ms[(1) as usize];
            (&raw const ms[(0) as usize])
                .bind_lvalue_const()
                .operator_lt(LvalueRef::bind(_o))
        }) == (8))
    );
    let mut b1: Boolish = Boolish { v: 1 };
    let mut b2: Boolish = Boolish { v: 2 };
    {
        temporary!(__tmp_4: MyBool = ZeroInitialization::zero_init());
        assert!(
            ((&(*(temporary!(
                __tmp_4 = ({
                    let _a: Boolish = b1;
                    operator_eq_6(_a, Boolish { v: 1 })
                })
            ))))
                .bind_lvalue_const()
                .to_bool())
        )
    };
    {
        temporary!(__tmp_5: MyBool = ZeroInitialization::zero_init());
        assert!(
            (!((&(*(temporary!(
                __tmp_5 = ({
                    let _a: Boolish = b2;
                    operator_lt_7(_a, b1)
                })
            ))))
                .bind_lvalue_const()
                .to_bool()))
        )
    };
    let mut lt: MyBool = ({
        let _a: Boolish = b1;
        operator_lt_7(_a, b2)
    });
    assert!((lt.value));
    let mut bs: [Boolish; 3] = [Boolish { v: 3 }, Boolish { v: 1 }, Boolish { v: 2 }];
    {
        temporary!(__tmp_6: *mut Boolish = ZeroInitialization::zero_init());
        temporary!(__tmp_7: *mut Boolish = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_6 = bs.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_7 = bs.as_mut_ptr().offset((3) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Boolish {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Boolish;
                let __b = __at(__y) as *const Boolish;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    assert!(
        ((((bs[(0) as usize].v) == (1)) && ((bs[(1) as usize].v) == (2)))
            && ((bs[(2) as usize].v) == (3)))
    );
    let mut ri1: RefInt = RefInt { v: 1 };
    let mut ri2: RefInt = RefInt { v: 2 };
    assert!(
        ((&raw const (*(((&raw const ri1)
            .bind_lvalue_const()
            .operator_eq(LvalueRef::bind(&ri2),))
        .as_ptr() as *mut RefBool)))
            .bind_lvalue_const()
            .to_bool())
    );
    let mut ris: [RefInt; 2] = [RefInt { v: 1 }, RefInt { v: 2 }];
    {
        temporary!(__tmp_8: *mut RefInt = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *mut RefInt = ZeroInitialization::zero_init());
        assert!(
            (({
                let mut __v: *mut RefInt = ZeroInitialization::zero_init();
                {
                    let __it = (temporary!(__tmp_8 = ris.as_mut_ptr()))
                        .bind_parameter_object()
                        .as_ptr();
                    let __last = (temporary!(__tmp_9 = ris.as_mut_ptr().offset((2) as isize)))
                        .bind_parameter_object()
                        .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&(ri2)).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    Constructor::construct((&raw mut __v), (__it.bind_rvalue(),));
                };
                __v
            }) == (ris.as_mut_ptr()))
        )
    };
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for X {
    type Result = i32;
    unsafe fn less(__return: *mut i32, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: Self = (*a);
                operator_lt_2(_a, (*b))
            }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Mixed {
    type Result = i32;
    unsafe fn less(__return: *mut i32, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            (&raw const (*a))
                .bind_lvalue_const()
                .operator_lt(LvalueRef::bind(b)),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Boolish {
    type Result = MyBool;
    unsafe fn less(__return: *mut MyBool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: Self = (*a);
                operator_lt_7(_a, (*b))
            }),
        );
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for RefInt {
    type EqualResult = LvalueRef<RefBool>;
    unsafe fn equal(
        __return: *mut LvalueRef<RefBool>,
        a: LvalueRef<Self>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(LvalueRef::bind(
            &mut (*(((&raw const (*a))
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(b)))
            .as_ptr() as *mut RefBool)),
        ));
    }
}
impl ConvertibleTo<bool> for MyBool {
    unsafe fn convert(__return: *mut bool, from: RvalueRef<Self>) {
        let from = (from.as_ptr() as *mut Self);
        __return.write((&(*from)).bind_lvalue_const().to_bool());
    }
}
impl ConvertibleTo<bool> for RefBool {
    unsafe fn convert(__return: *mut bool, from: RvalueRef<Self>) {
        let from = (from.as_ptr() as *mut Self);
        __return.write((&(*from)).bind_lvalue_const().to_bool());
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ref_true_8);
}
